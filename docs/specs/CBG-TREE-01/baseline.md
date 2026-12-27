# D01 main baseline and qualification protocol

Revision 1.1 proposal · Exact control: `570d0cd234b8e3d8b3c20e4775965a7ae261b49e` on `main`, version 5.2.0, Rust minimum 1.90. The [old-dev measurements](https://github.com/rabii-chaarani/codebaseGraph/blob/70048a8310b085229bc80a3e6bb054584d42d6f4/docs/specs/CBG-TREE-01/baseline.md) remain historical and are not used as a main-based control.

## Executed control

The post-COD-166 [main CI run 51885751789](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/51885751789) completed successfully on this exact SHA. All 25 jobs passed, including repository policy, cargo audit, formatting, Clippy, publish dry-run, Windows and macOS unit/generation/integration shards, native artifacts and `required`. Earlier canceled hosted attempts do not replace this completed attempt. A passing control does not qualify later AST behavior.

| Control | Environment and command | Result |
| --- | --- | --- |
| Hosted full CI | GitHub Actions run 51885751789, main 570d0cd | 25/25 jobs successful |
| Local workspace suite | Linux x86-64, Rust 1.98.1, `CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR=/workspace/cod165-alignment-v2/target cargo test --locked --workspace --no-fail-fast -j 3` | Compiled, but many concurrent library tests reported `FAILED`; interrupted after 4m08 before summary (exit 130). Two reported failures passed when rerun alone from the exact compiled test binary. Full local parity remains open; hosted main CI is the completed control. |
| Cold and one-edit disk control | Linux 6.18.64 x86-64, overlayfs, Python 3.12.14; `python3 docs/specs/CBG-TREE-01/measure.py /workspace/cod165-alignment-v2/target/debug/codebase-graph` | Both builds passed; measured values below |
| Measurement failure path | `timeout 10s python3 docs/specs/CBG-TREE-01/measure.py /tmp/cod153-fail-cli`, where the executable wrote 1 MiB to stderr and exited 7 | Returned exit 7 promptly, recorded a bounded 2,000-byte stderr tail; no pipe deadlock |

The local CLI binary SHA-256 was `2974a8bfdf0b5180bc6a35a6b6397232ea7fa1642b22ec436ff39e81cd90ef0a`. The final cold/edit control was rerun with `measure.py` blob `c469f7aded8100efa0b5fba62ed8572a8def7b01` from approved spec SHA `d707799f22b5449bae458a3ceb5962b90cfd7b6c`. An earlier preliminary control used the pre-stderr-fix script at `33d7e27cd9acc41b009489d7a5fa814ec1ab054c`; its timings and edited final allocation are superseded by this table. The fixture contained eight Rust files with 16 functions each; the second run appended one function to one file. The script samples allocated file blocks every 50 ms, counts hardlinks once and excludes directory metadata, external caches and report files. The observed peak is a lower bound. The final fixture was `/tmp/cod153-main-control-7_y1_dd_`; raw CLI JSON and empty stderr files were saved alongside it as `-full` and `-changed` outputs.

| Direct run | Wall seconds | Start bytes | Sampled peak bytes | Final bytes | Rebuilt / reused artifacts | Nodes / edges |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Cold | 37.328 | 0 | 48,648,192 | 48,648,192 | 8 / 0 | 2,234 / 4,393 |
| One edit | 35.279 | 48,648,192 | 85,291,008 | 53,362,688 | 1 / 7 | 2,242 / 4,410 |

The concurrent local run did not produce a final failure list because it was interrupted. Its observed failures included graph query/search and install/watch tests. Exact reruns of `adapters::cli::tests::graph::graph_query_reads_native_database` and `adapters::cli::tests::install::install_configures_selected_agent_hook_and_persists_advisory_ownership` each passed (1/1, 1,158 filtered out). No source change was made. The cause remains unresolved; this is a local suite limitation, not a qualification pass or an assertion that the full suite is healthy locally.

## Measurement protocol

Freeze a manifest of source paths and SHA-256 hashes, filters, grammar versions, settings and control/candidate SHAs. Use isolated stores and volumes. Run at least three matched pairs in alternating order for cold, no-op, one edit, rename, deletion, full replacement and automatic migration. Count allocated blocks once per device/inode; include trees, indexes, manifests, scratch, retained legacy bytes and complete stores. Sample simultaneous peak per volume, including open unlinked files, and report both absolute peak and additional peak over initial allocation. Record wall time, CPU, peak RSS, written bytes, parsed/reused files, nodes and edges. Save raw commands, logs, machine/OS/CPU/memory/filesystem/compiler/profile and available space. Report failures and sample gaps.

Use the same source fixture and settings for old-format 4.2.1 and 5.2.0 migration controls, but never activate a live store. For search, disconnect source after indexing and compare offline results with a direct Tree-sitter walk. For native patterns, hash the same bytes used by QueryCursor and exercise stale, missing, unreadable, canceled and deadline-limited requests. On Windows x64 and macOS ARM64, use the repository's required native checks and preserve raw artifacts. One warm-up plus 100 identical ordered navigation requests per persistent process supplies a p95 latency sample; publish the full sample set. Separate cold and warm query caches. Missing evidence leaves the affected target open.
