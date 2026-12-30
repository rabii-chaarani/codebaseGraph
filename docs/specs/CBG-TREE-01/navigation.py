"""D10 persistent stdio navigation and offline equivalence checks."""
import json
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from qualify import fixture, digest


def p95(samples):
    if len(samples) != 100:
        raise ValueError('expected 100 samples')
    return sorted(samples)[94]


def checked(reply):
    result = reply.get('result', {})
    if 'error' in reply or result.get('isError') or not result.get('structuredContent'):
        raise ValueError(str(reply)[:1000])
    return result['structuredContent']


def request(server, number, method, params):
    message = dict(jsonrpc='2.0', method=method, params=params)
    if number:
        message['id'] = number
    server.stdin.write(json.dumps(message) + '\n')
    server.stdin.flush()
    if number:
        reply = json.loads(server.stdout.readline())
        if reply.get('id') != number:
            raise ValueError(reply)
        return reply


def series(server, name, args, offset):
    times = []
    params = dict(name=name, arguments=dict(args, include_structured_content=True))
    for index in range(101):
        start = time.perf_counter_ns()
        result = checked(request(server, offset + index, 'tools/call', params))
        times.append((time.perf_counter_ns() - start) / 1e6)
        if index == 0:
            expected = result
        elif result != expected:
            raise ValueError(f'inconsistent {name} at sample {index}')
    return dict(params=params, first_ms=times[0], warm_ms=times[1:],
                p95_ms=p95(times[1:]), result=expected)


def verify(data, indexed, nav, query):
    if (not query['complete'] or query['issues'] or query['truncated']
            or len(query['matches']) != 16 or indexed['truncated']
            or len(indexed['nodes']) != 16):
        raise ValueError('incomplete results')
    verify_context(nav)
    verify_captures(data, query['matches'], indexed['nodes'])


def verify_context(nav):
    if nav['truncated'] or len(nav['nodes']) != 1 or nav['nodes'][0]['preview'] != 'item_0_0':
        raise ValueError('wrong context')


def verify_captures(data, matches, nodes):
    for index, (match, node) in enumerate(zip(matches, nodes, strict=True)):
        capture = match['captures'][0]
        start, end = capture['bytes']['start'], capture['bytes']['end']
        if (data[start:end] != f'item_0_{index}'.encode()
                or capture['id']['tree_key'] != node['id']['tree_key']
                or not node['bytes']['start'] <= start < end <= node['bytes']['end']):
            raise ValueError('capture differs from frozen source or offline index')


def offline(cli, root):
    path = 'src/unit0.rs'
    source = root / path
    def call(*args):
        return json.loads(subprocess.check_output(
            [cli, *args, '--repo-root', str(root), '--json'], cwd=root))
    call('build', '--mode', 'full', '--single-thread', '--no-git')
    def search():
        return call('codebase-search', '--kind', 'function_item', '--path', path, '--limit', '100')
    indexed = search()
    source.rename(root / 'disconnected')
    if indexed != search() or len(indexed['nodes']) != 16:
        raise ValueError('disconnected results changed or incomplete')
    (root / 'disconnected').rename(source)
    return source, indexed


def trial(cli, root, cohort):
    fixture(root, cohort)
    source, indexed = offline(cli, root)
    path = str(source.relative_to(root))
    before = digest(source)
    command = [cli, 'mcp', 'start', '--refresh-policy', 'off', '--repo-root', str(root)]
    with subprocess.Popen(command, cwd=root, stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, text=True) as server:
        try:
            request(server, 1, 'initialize', dict(protocolVersion='2025-11-25',
                    capabilities={}, clientInfo=dict(name='qualification', version='1')))
            request(server, 0, 'notifications/initialized', {})
            nav = series(server, 'graph_context', dict(path=path, byte=8), 2)
            query = series(server, 'graph_query', dict(language='rust', path=path,
                           query='(function_item name: (identifier) @name)'), 103)
        finally:
            server.stdin.close()
        if server.wait(timeout=30) or digest(source) != before:
            raise ValueError('server failure or changed input')
    verify(source.read_bytes(), indexed, nav["result"], query["result"])
    return dict(cohort=cohort, command=command, sha256=before, offline=indexed,
                navigation=nav, query=query)


if __name__ == '__main__':
    for cohort in ('eligible', 'whole'):
        for _ in range(3):
            with tempfile.TemporaryDirectory() as tmp:
                print(json.dumps(trial(sys.argv[1], Path(tmp), cohort)), flush=True)
