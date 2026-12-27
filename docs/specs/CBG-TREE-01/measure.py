import hashlib
import json
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

cli = Path(sys.argv[1]).resolve(strict=True)
root = Path(tempfile.mkdtemp(prefix="cod153-main-control-", dir="/tmp"))
source = root / "src"
source.mkdir()
for i in range(8):
    (source / f"unit{i}.rs").write_text("".join(
        f"pub fn item_{i}_{j}(x: i64) -> i64 {{ x + {j} }}\n" for j in range(16)
    ))

def allocated():
    seen = {}
    for path in (root / ".codebaseGraph").rglob("*"):
        try:
            stat = path.lstat()
        except FileNotFoundError:
            continue
        if path.is_file():
            seen[stat.st_dev, stat.st_ino] = stat.st_blocks * 512
    return sum(seen.values())

def measure(mode):
    started = time.monotonic()
    peak = initial = allocated()
    output = root.parent / f"{root.name}-{mode}.json"
    error_output = root.parent / f"{root.name}-{mode}.stderr"
    with output.open("xb") as stream, error_output.open("xb") as error_stream:
        process = subprocess.Popen([
            str(cli), "build", "--repo-root", str(root), "--mode", mode,
            "--no-git", "--single-thread", "--json"
        ], cwd=root, stdout=stream, stderr=error_stream)
        while process.poll() is None:
            peak = max(peak, allocated())
            time.sleep(0.05)
        process.wait()
    with error_output.open("rb") as error_stream:
        error_stream.seek(max(0, error_output.stat().st_size - 2000))
        error = error_stream.read().decode("utf-8", errors="replace")
    final = allocated()
    print(json.dumps({
        "mode": mode, "exit": process.returncode,
        "wall_seconds": round(time.monotonic() - started, 3),
        "initial_bytes": initial, "sampled_peak_bytes": max(peak, final),
        "final_bytes": final, "stdout": str(output), "stderr": error[-2000:]
    }), flush=True)
    if process.returncode:
        sys.exit(process.returncode)

print(json.dumps({"root": str(root), "cli_sha256": hashlib.file_digest(cli.open("rb"), "sha256").hexdigest()}), flush=True)
measure("full")
with (source / "unit0.rs").open("a") as stream:
    stream.write("pub fn extra() {}\n")
measure("changed")
