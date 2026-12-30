"""Observe private JSON lifetime during a real debug Direct build."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile


def check(binary, root):
    (root / "src").mkdir()
    (root / "src/lib.rs").write_text("pub fn sample() -> i32 { 42 }\n")
    state = root / ".codebaseGraph"
    command = [binary, "build", "--repo-root", root, "--no-git",
               "--single-thread", "--mode", "full", "--json"]
    result = subprocess.run(command, cwd=root, capture_output=True, check=True)
    assert json.loads(result.stdout)["database_written"]
    staging, = state.glob("direct-runs/*/staging")
    assert list(staging.glob("*.csv")), "fixture must retain connector inputs"
    remaining = sorted(p.name for p in staging.glob("*.json"))
    assert not remaining, f"consumed JSON inputs still present: {remaining}"


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as temp:
        check(Path(sys.argv[1]).resolve(), Path(temp).resolve())
