# Main-based test inventory · CBG-TREE-01

Revision 1.1 proposal. This inventory is pinned to `main` `570d0cd234b8e3d8b3c20e4775965a7ae261b49e`. The [old-dev inventory](https://github.com/rabii-chaarani/codebaseGraph/blob/70048a8310b085229bc80a3e6bb054584d42d6f4/docs/specs/CBG-TREE-01/tests.md) remains historical. Tests of the retired MCP HTTP daemon are already absent on main; do not port them. Existing main tests remain active until their owning behavior is deliberately replaced and equivalent assertions exist.

| Gate | Current-main boundary and baseline files | New observable checks |
| --- | --- | --- |
| A1 | Full workspace suite; required CI workflow; parser, storage, CLI and stdio MCP suites | Exact main control, failures, disk/time controls and source ownership |
| A2 | `src/parser/tree_sitter.rs`, parser unit tests and grammar profiles | Differential named preorder, field/ordinal, malformed/missing nodes, all supported grammars, depth and limits |
| A3 | Parser and artifact test owners | Deterministic bytes/receipts, malformed/truncated frames, size and window bounds, checksum, cross-platform decode |
| A4 | `tests/generation_storage.rs`, `tests/storage_foundation.rs`, `tests/storage_maintenance.rs` | Immutable tree/index generation, reuse, race/fault recovery, retained readers, no duplicate payload |
| A5 | `src/api/graph_read.rs` and CLI graph tests | Offline search/context against direct tree walk; stable ordering, limits, stale IDs, no source read |
| A6 | Parser query and graph-read owners | Native S-expression matches/predicates, source hash and grammar binding, missing/stale source, cancellation and deadlines |
| A7 | `src/adapters/mcp/stdio.rs`, tool schema tests, CLI graph/MCP tests, hooks | Rust/CLI/MCP parity, stdio framing, invalid/removed options, no HTTP daemon |
| A8 | `tests/refresh_recovery_process.rs`, storage foundation/maintenance, lifecycle faults | Managed and Direct 4.2.1/5.2.0 fixtures, failure before/after commit, ENOSPC, held readers, restart, no read-triggered migration |
| A9 | Workspace tests, repository policy, package and install checks | No ontology/semantic/database producer or fallback; retired API/tests replaced with explicit rejection assertions |
| A10 | Full hosted native matrix and matched performance controls | Linux, Windows x64, macOS ARM64 correctness, disk, time, memory, write volume and artifacts |

For each slice run the unchanged suite first and record baseline failures. Add a requirement-derived test and confirm the expected red result before implementation. Run focused tests, affected integration tests, formatting, Clippy, audit, repository policy, packaging and full hosted CI on the final commit. Bind independent review and performance/correctness verification to that same commit. Never treat a prior dev test run or a passing unit suite alone as acceptance on main. Preserve current storage and transport tests until the authorized retirement slice; any removed test needs a mapped replacement and explicit scope approval.
