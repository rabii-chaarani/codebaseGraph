# A7b · [COD-231](https://linear.app/codebasegraph/issue/COD-231) · Resolve Rust free functions and explicit crate imports

[Contract](spec.md) 63326baa9ec195c0ee34986ec60310e0476ee9f1. Staging base 5415d82a5e51a7b87e5e12f0abe909d9b67e74ac. Coordinator owns work and review. Engineering Decisions approves scope and staging. No changes to persistent storage or build.

R7/A7b. Extend the same operations to simple Rust free functions, typed parameters, ordinary let bindings after initialization and direct bare calls. Support a single explicit use crate::module::function with optional alias from src/lib.rs or src/main.rs declaring mod module; to a unique src/module.rs or src/module/mod.rs with a directly public function. Use snapshot shape only, conservatively reject attributes, private targets, ambiguous paths, macros, nontrivial patterns and unsupported scopes. Exercise lexical shadowing, import verification, scoped impact, calls and references in Rust. Preserve TypeScript and Python behavior, tool contracts and zero implementation lint.

Writable files src/api/graph_read/semantic/*.rs, tests/syntax_api.rs, tests/support/semantic/*.rs and docs/mcp.md. Same lease, budgets and architecture.

Record approvals and results here or in approval.md and results.md. Red/green tests, syntax parity, strict Clippy and unchanged AST Metrics policy. Prior verified staging tests are the baseline. Full workspace reconciliation at A8.
