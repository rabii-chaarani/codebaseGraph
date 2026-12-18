"""Run against an installed fixture: python3 contract.py BINARY REPO_ROOT."""
import json
import statistics
import subprocess
import sys
import time
from pathlib import Path

SYMBOL = "calculate_invoice_total"
CALLS = {
    "graph_health": {},
    "graph_search": {"query": SYMBOL},
    "graph_context": {"query": SYMBOL, "profile": "definitions"},
    "graph_query": {"statement": "MATCH (n:Function) RETURN n.label ORDER BY n.label", "limit": 10},
    "graph_schema": {},
    "graph_query_helpers": {},
    "graph_architecture_queries": {},
    "graph_syntax": {"language": "python"},
}


def rpc(proc, method, params, request_id=None):
    request = dict(jsonrpc="2.0", method=method, params=params)
    if request_id is not None:
        request["id"] = request_id
    print(json.dumps(request), file=proc.stdin, flush=True)
    if request_id is not None:
        response = json.loads(proc.stdout.readline())
        assert response["id"] == request_id and response["jsonrpc"] == "2.0"
        return response["result"]


def contract(proc):
    init = rpc(proc, "initialize", dict(protocolVersion="2025-11-25", capabilities={},
               clientInfo=dict(name="contract", version="1")), 1)
    print(init["serverInfo"])
    rpc(proc, "notifications/initialized", {})
    tools = rpc(proc, "tools/list", {}, 2)["tools"]
    assert sorted(t["name"] for t in tools) == sorted(CALLS)
    snapshot = Path(__file__).with_name("tools.json")
    assert sorted(tools, key=lambda t: t["name"]) == json.loads(snapshot.read_text())
    for i, (tool, args) in enumerate(CALLS.items(), 3):
        result = rpc(proc, "tools/call", dict(name=tool, arguments=dict(
            args, output_format="json", include_structured_content=True)), i)
        assert not result.get("isError"), result
        data = result["structuredContent"]
        assert data and data == json.loads(result["content"][0]["text"])
        if tool in ("graph_search", "graph_context"):
            assert any(r["label"] == SYMBOL for r in data["results"])
        if tool == "graph_query":
            assert [SYMBOL] in data["rows"]
        if tool == "graph_health":
            assert data["ok"] and data["graph_readable"]
    samples = []
    for i in range(20):
        start = time.monotonic()
        result = rpc(proc, "tools/call", dict(name="graph_search", arguments=CALLS["graph_search"]), 20+i)
        assert not result.get("isError")
        samples.append((time.monotonic()-start)*1000)
    print("warm search p95 ms", sorted(samples)[18], "calls/s", 1000/statistics.mean(samples))


if __name__ == "__main__":
    with subprocess.Popen([sys.argv[1], "mcp", "start", "--repo-root", sys.argv[2],
                           "--refresh-policy", "off"], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, text=True) as server:
        try:
            contract(server)
        finally:
            server.stdin.close()
            server.wait(timeout=10)
        assert server.returncode == 0
