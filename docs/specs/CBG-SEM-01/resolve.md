# A4 · [COD-226](https://linear.app/codebasegraph/issue/COD-226) · Expose graph_resolve through the API and MCP

[Contract](spec.md) 63326baa9ec195c0ee34986ec60310e0476ee9f1. Staging base 49e31b4eec0aae26a3be7044d506e7c7b84623de. Coordinator owns work and review. Engineering Decisions approves scope and staging. No changes to persistent storage or build.

A4a. Register resolve (API and MCP graph_resolve only) alongside all seven existing tools. Accept one node_id or path and byte through the existing validation path. Reject extra fields and mixed targets. Return A2/A3 Resolution plus generation. Preserve presentation, deadlines, ownership, lease and read concurrency. Tests must prove exact catalog, invalid requests, Rust API and stdio behavior. No separate CLI command. Outgoing calls follow in a separate A4b PR.

Writable source paths are src/api/syntax/{catalog,validate,read}.rs and private child modules therein, src/api/execution_context.rs, src/api/core/registry.rs, src/adapters/mcp/tools/{spec,tests/mod}.rs, src/adapters/cli/install/verify/checks.rs, tests/{syntax_api,semantic}.rs, tests/support/{rmcp/tools.json,rmcp/README.md,mcp_client_fixture.rs}, docs/mcp.md. Split only affected legacy files by responsibility to meet lint. Amend exact fixture expectations additively, retain all prior tool checks. No changes to the decision rules or persistence.

Record approvals and results here or in approval.md and results.md. Red/green tests, syntax parity, strict Clippy and unchanged AST Metrics policy. Prior verified staging tests are the baseline. Full workspace reconciliation at A8.
