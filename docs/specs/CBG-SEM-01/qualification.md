# A8 · [COD-232](https://linear.app/codebasegraph/issue/COD-232) · Verify transient semantic reads and record integrated performance

[Contract](spec.md) 63326baa9ec195c0ee34986ec60310e0476ee9f1. Staging base 8f9ae32d923d98327e2355fe562c13e5091fe71b. Coordinator owns work and review. Engineering Decisions approves scope and staging. No changes to persistent storage or build.

R8/A8. Add a reproducible Rust fixture for cold first and repeated semantic operations on a small multi-file repository, compare the syntax store byte for byte, verify generation, results and file counts, reject partial reads as benchmark successes. Report latency objectives separately from process startup and full platform qualification. Record full Linux workspace, actual MCP parity, unchanged AST Metrics policy and scoped zero, sole review limits and aggregate PR references. Resolve delivery record numbering against canonical requirement IDs. No new production behavior. Writable tests/syntax_api.rs and tests/support/semantic/*.rs, docs/mcp.md and docs/specs/CBG-SEM-01/*.md. Rerun added tests, full workspace, strict Clippy, fmt and diff. Staging only.

Record approvals and results here or in approval.md and results.md. Red/green tests, syntax parity, strict Clippy and unchanged AST Metrics policy. Prior verified staging tests are the baseline. Full workspace reconciliation at A8.
