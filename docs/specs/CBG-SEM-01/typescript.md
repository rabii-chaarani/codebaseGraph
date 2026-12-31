# A7 · [COD-230](https://linear.app/codebasegraph/issue/COD-230) · Resolve TypeScript lexical bindings and relative named imports

[Contract](spec.md) 63326baa9ec195c0ee34986ec60310e0476ee9f1. Staging base 65c033e7c6f5dd2c04cac970c9fe289947835446. Coordinator owns work and review. Engineering Decisions approves scope and staging. No changes to persistent storage or build.

R7/A7a. Add TypeScript support to existing operations. Prove simple top-level functions, parameters, block locals, direct calls and one explicit named value import (optional alias) from ./module to an indexed sibling .ts or index.ts with a named exported function. Reject competing paths, type-only imports, default exports, indirect calls and unsupported scopes. Use conservative source span checks for anonymous keywords. Test local shadowing, aliases, exclusions, resolution, outgoing, scoped reverse and impact in Rust. Keep existing tools and Python behavior unchanged.

Writable files src/api/graph_read/semantic/*.rs, tests/syntax_api.rs, tests/support/semantic/*.rs and docs/mcp.md. Same lease, budgets and architecture.

Record approvals and results here or in approval.md and results.md. Red/green tests, syntax parity, strict Clippy and unchanged AST Metrics policy. Prior verified staging tests are the baseline. Full workspace reconciliation at A8.
