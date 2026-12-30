# COD-159 · D07 · Syntax consumers

[Issue](https://linear.app/codebasegraph/issue/COD-159) · [R7/A7](spec.md) · [inventory](tests.md).
Baseline staging 320bb12b0c2274a8438748e9250d354777cf7e61. Coordinator owns implementation.
D04–06 supply immutable reads, navigation and verified native patterns.
The existing writer still publishes v5. A staging-only process selection
CODEBASE_GRAPH_AST_V6=1 activates the entire v6 consumer contract for
isolated tests before D08 switches producers and makes it unconditional.
D09 removes v5 and any selection code before promotion. Never infer mode
from storage, retry on v5, migrate on read or change a live install.
Keep v5 controls running unchanged through the transition. No release.

ApiCore owns validation, descriptors and dispatch via OperationInvocation.
Reject old typed graph requests, profiles, layers, statements and retired
tools in v6. Keep write, watcher, coordinator admission, framing and
cancellation ownership. Bind repository/config with the existing selector.
Read only the pinned .codebaseGraph/syntax-v6 store under that root.
Reject ambiguous database or manifest overrides. D08 must use the same
path and grammar fingerprint (pinned grammar dependency and parser options).
Health reports format, generation, diagnostics, freshness and pending migration.
A missing store cannot satisfy search, context or native queries.

Expose only health, syntax, schema, query-helpers, search (query, kind,
label, path), context (node_id and relation or path and byte), and query
(language, query and optional path). Respect bounded limits and execution
budget. CLI and MCP translate JSON or block output, hooks use syntax
search and optional wiki translates node identities without semantic inference.

Writable owners are src/api/{core,core.rs,mod.rs,syntax,syntax.rs,normalization.rs},
src/api/graph_read/offline/{mod,context}.rs, src/adapters/{cli,mcp},
src/agent_hooks, crates/k-wiki/src/graph_context, tests/syntax_api.rs
and this spec directory. Preserve old tests. Add red then green isolated
tests for discovery, parity, navigation, health, errors and source mismatch.
Run affected suites, formatting, strict workspace Clippy and duplication
and complexity checks. Allow aggregate-only metric drift with no new
method findings or clones. Independent verification, adversarial and final
review precede a staging PR. Full reconciliation and CI precede main.
