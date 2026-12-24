# COD-163 · Verification

Source commit 605d5bfbcd38e19883150c13e112675784220407 against dev
466d6faa6153fac24e1f742a39a88af7b662481d. See [scope](spec.md) and
[decision](approval.md). The coordinator used Rust 1.98.1 on Linux
x86-64 and the existing workspace test settings. Follow-up evidence is
tracked in [COD-163](https://linear.app/codebasegraph/issue/COD-163)
and [PR 805](https://github.com/rabii-chaarani/codebaseGraph/pull/805).

## A1 · Reproduce and verify the audit

Cargo audit 0.22.2 used RustSec database
16b8ab8efae40c926b5a94e9412c0475ac6dbd00. The original lock failed
with the five advisories in the spec. The corrected one passed.
The existing CI exception for time remains conditional on parsing
being disabled. The same four warnings remain on both snapshots,
for cxx, rustix, tokio and the yanked pin-project-lite version.
No warning policy or workflow changed.

```sh
cargo tree -e features -i time --locked > /tmp/cod163-time-features.txt
if grep -q 'time feature "parsing"' /tmp/cod163-time-features.txt; then exit 1; fi
cargo audit --ignore RUSTSEC-2026-0009
git show 466d6fa:Cargo.lock > /tmp/cod163-control.lock
cargo audit --no-fetch --ignore RUSTSEC-2026-0009 --file /tmp/cod163-control.lock
```

## A2 · Minimal resolution

```sh
cargo update --offline -p ammonia --precise 4.1.11
cargo update --offline -p serde_json --precise 1.0.157
cargo update --offline -p url --precise 2.5.9
cargo tree --locked --workspace -i url
cargo tree --locked --workspace -i foldhash@0.2.0
git diff 466d6fa -- Cargo.lock
```

url 2.5.9 requires form_urlencoded 1.2.3. serde_json 1.0.157
requires foldhash 0.2 with the enabled features. cxx 1.0.138 still
uses foldhash 0.1.5. No other versions changed. The five new versions
declare minimum Rust versions of 1.80 or earlier. This checks declared
compatibility with the wiki's 1.82 floor, without claiming an execution
on 1.82. The workspace requires Rust 1.98.

## A3 · Caller and package checks

Formatting, strict Clippy and Git whitespace passed. Cargo verified the
root package in dry-run mode. The archive measured 7,935,803 bytes under
the 10,485,760-byte cap. Wiki packaging passed. No upload occurred.
Use the [D01 Linux reaper and test-home instructions](https://github.com/rabii-chaarani/codebaseGraph/blob/220fbb11aa9dc804ab2f5eef6813ab2cd20dd08b/docs/specs/CBG-TREE-01/baseline.md)
for workspace tests. Keep hosted and local results distinct.

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_TARGET_DIR=/workspace/scratch/tree6-target
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings -D dead_code -D unused_imports -D unreachable_code
cargo publish --dry-run --locked
cargo package --locked --no-verify
cargo run --locked -p xtask -- verify-crate-size "$CARGO_TARGET_DIR/package/codebase-graph-4.2.1.crate"
cargo package -p k-wiki --locked --no-verify --config 'patch.crates-io.codebase-graph.path="."'
python3 /tmp/tree6-reap.py cargo test --locked --offline --workspace --no-fail-fast -j 3
```
