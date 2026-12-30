"""Linux D10 Direct measurements. Run with pinned 5.2, syntax, 4.2 executables."""
import hashlib
import json
import os
import platform
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path


def order(pair):
    return ('control', 'syntax')[::1 if pair % 2 == 0 else -1]


def fixture(root, cohort):
    src = root / 'src'
    src.mkdir(exist_ok=True)
    for i in range(8):
        (src / f'unit{i}.rs').write_text(''.join(
            f'pub fn item_{i}_{j}(x: i64) -> i64 {{ x + {j} }}\n' for j in range(16)
        ))
    if cohort == 'whole':
        (root / 'README.md').write_text('# Example\n\nThe eight Rust modules.\n')


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def allocated(root, pids, gaps=None):
    seen = {}
    def add(stat):
        seen[stat.st_dev, stat.st_ino] = stat.st_blocks * 512
    for folder, _, names in os.walk(root):
        for name in names:
            try:
                add(os.lstat(os.path.join(folder, name)))
            except FileNotFoundError:
                pass
    for pid in pids:
        deleted_files(pid, root, gaps, add)
    return sum(seen.values())


def deleted_files(pid, root, gaps, add):
    directory = Path(f'/proc/{pid}/fd')
    try:
        for fd in directory.iterdir():
            try:
                target = os.readlink(fd)
                if target.startswith(str(root) + '/') and target.endswith(' (deleted)'):
                    add(fd.stat())
            except FileNotFoundError:
                pass
    except PermissionError:
        if gaps is None:
            raise
        gaps.append(pid)
    except (FileNotFoundError, ProcessLookupError):
        pass


def processes(pid, gaps):
    pending = [pid]
    seen = set()
    while pending:
        current = pending.pop()
        if current in seen:
            continue
        seen.add(current)
        for task in Path(f'/proc/{current}/task').glob('*/children'):
            try:
                pending.extend(map(int, task.read_text().split()))
            except PermissionError:
                gaps.append(current)
            except (FileNotFoundError, ProcessLookupError):
                pass
    return seen


def sample(child, store, start, peak):
    last = start
    gaps = []
    gap = count = 0
    try:
        while True:
            pid, status, usage = os.wait4(child.pid, os.WNOHANG)
            now = time.monotonic()
            gap = max(gap, now-last)
            last = now
            if pid:
                child.returncode = os.waitstatus_to_exitcode(status)
                break
            if now-start > 300:
                os.killpg(child.pid, signal.SIGKILL)
            peak = max(peak, allocated(store, processes(child.pid, gaps), gaps))
            count += 1
            time.sleep(.05)
    finally:
        if child.returncode is None:
            child.kill()
            child.wait()
    return usage, now-start, peak, count, gap, gaps


def measure(root, command):
    store = root / '.codebaseGraph'
    initial = peak = allocated(store, [])
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        start = time.monotonic()
        child = subprocess.Popen(command, cwd=root, stdout=out, stderr=err,
                                 start_new_session=True)
        usage, elapsed, peak, count, gap, gaps = sample(child, store, start, peak)
        final = allocated(store, [])
        out.seek(0)
        err.seek(0)
        return dict(command=command, exit=child.returncode, seconds=elapsed,
                    cpu=usage.ru_utime+usage.ru_stime, rss_kib=usage.ru_maxrss,
                    written_bytes=usage.ru_oublock*512, samples=count, max_gap=gap, inaccessible=gaps,
                    initial=initial, peak=max(peak, final), final=final,
                    additional=max(peak, final)-initial,
                    stdout=out.read().decode(errors='replace'),
                    stderr=err.read().decode(errors='replace'))


def emit(**data):
    print(json.dumps(data), flush=True)


def run(root, binary, stage, **tags):
    mode = 'full' if stage in ('cold', 'replace', 'seed') else 'changed'
    inputs = {str(p.relative_to(root)): digest(p)
              for p in sorted(root.glob('src/*')) + list(root.glob('*.md'))}
    result = measure(root, [binary, 'build', '--repo-root', str(root), '--mode',
                            mode, '--no-git', '--single-thread', '--json'])
    emit(stage=stage, inputs=inputs, **tags, **result)
    if result['exit']:
        return False
    report = json.loads(result['stdout'])
    return report.get('storage_format') == 'syntax-v6' if tags['side'] == 'syntax' and stage != 'seed' else True


def sequence(root, cli, **tags):
    src = root / 'src'
    for stage in ('cold', 'noop', 'edit', 'rename', 'delete', 'replace'):
        if stage == 'edit':
            with (src / 'unit0.rs').open('a') as f:
                f.write('pub fn extra() {}\n')
        if stage == 'rename':
            (src / 'unit1.rs').rename(src / 'renamed.rs')
        if stage == 'delete':
            (src / 'renamed.rs').unlink()
        if stage == 'replace':
            fixture(root, tags['cohort'])
        if not run(root, cli, stage, **tags):
            break


def main(control, syntax, old):
    bins = {'control': control, 'syntax': syntax, 'old': old}
    emit(machine=platform.uname()._asdict(), cpu=Path('/proc/cpuinfo').read_text().split('\n\n')[0],
         memory=Path('/proc/meminfo').read_text(), space=shutil.disk_usage('/tmp'),
         filesystem=subprocess.check_output(['stat','-f','-c','%T','/tmp'], text=True),
         rust=subprocess.check_output(['rustc','-Vv'], text=True),
         profile='dev', binaries={k: digest(Path(v)) for k, v in bins.items()})
    for pair in range(3):
        for cohort in ('eligible', 'whole'):
            for predecessor in (None, 'control', 'old'):
                for side in order(pair):
                    with tempfile.TemporaryDirectory(prefix='tree10-', dir='/tmp') as tmp:
                        root = Path(tmp)
                        fixture(root, cohort)
                        tags = dict(pair=pair, cohort=cohort, side=side, predecessor=predecessor)
                        if predecessor is None:
                            sequence(root, bins[side], **tags)
                        elif run(root, bins[predecessor], 'seed', **tags):
                            target = bins[predecessor] if side == 'control' else syntax
                            run(root, target, 'migration', **tags)


if __name__ == '__main__':
    main(*sys.argv[1:])
