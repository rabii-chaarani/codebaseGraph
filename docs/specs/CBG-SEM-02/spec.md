# CBG-SEM-02 · Semantic coverage for every built-in profile

Revision 1 · [COD-233](https://linear.app/codebasegraph/issue/COD-233) · coordinator owns delivery and verification, Engineering Decisions approves scope and each staging merge. Maintainer request “You need to add semantic support for all languages that codebaseGraph supports”. Staging 643f7c27d4b958050a539ac77e9add77fc7425ff carries the runtime released in 6.1.0. No promotion or release here.

## Existing contract

Extend [CBG-SEM-01](../CBG-SEM-01/spec.md) within [runtime boundaries](../../../knowledge/architecture/graph-runtime.md). Nine built-in grammars lack binding rules. Implement static, opt-in navigation for all twelve profiles in src/profiles.rs. Use only named nodes and complete token previews in the leased syntax snapshot. Reuse the graph read owner, API/MCP operations, scoped reverse verification, cancellation, time, file, byte and traversal limits, identity, diagnostics and cleanup. No writes, new dependencies, live source, compiler, new permission, protocol, ontology, cache or index. No changes to syntax behavior, Python, TypeScript or Rust contracts. Unsupported, ambiguous, incomplete and unresolved answers retain the existing contract. Never turn mere spelling into a confirmed call. Reindex stale input through the existing build operation.

## Behavior and acceptance

Each executable profile must demonstrate resolution, verified scoped references, direct outgoing and incoming calls and transitive impact with exact locations. Check local shadowing, ambiguity or unsupported forms and stable ordering with actual grammar fixtures in Rust. Scope is the supported static subset, with same-file proof unless specified. No build-system discovery, includes, linking, dynamic dispatch, implicit imports, generic specialization or compiler-level typing.

- R1/A1 · [COD-234](https://linear.app/codebasegraph/issue/COD-234). JavaScript and TSX function declarations, simple parameters, lexical locals and same-profile relative named value imports including aliases. Distinguish JSX expression reads from markup and unsupported patterns. Preserve TypeScript behavior.
- R2/A2 · Go, C and C++ single-source free functions and bare calls, simple parameters and local declarations. Respect visibility and shadowing. Decline uncertain pointers, overloaded functions, methods and unsupported binding contexts.
- R3/A3 · Fortran case-insensitive explicit procedure names, CALL, simple locals and dummy arguments. WebAssembly text named module functions, named parameter and local instructions and direct call, including folded syntax. Keep namespaces separate. Exclude numeric and indirect targets from confirmed edges.
- R4/A4 · HTML literal document IDs, local fragment and single ID references. CSS custom property declarations and var() uses as static declaration links only. Preserve case and reject duplicate targets. No DOM execution, cascade simulation or fabricated function calls. Existing non-function handling applies to calls and impact. Compare exercised profiles to the built-in catalog and rerun the workspace.

## Execution and evidence

Each delivery extends src/api/graph_read/semantic/*.rs and private submodules as needed. Writable tests are tests/syntax_api.rs, tests/support/semantic/*.rs and the semantic unit test module. Documentation is docs/mcp.md and this directory. Reuse the existing read pipeline. No other writers. Test each behavior red before green, run affected suites, real MCP parity, formatting, strict workspace Clippy and AST Metrics with unchanged configuration and zero implementation findings. Compare full lint separately. Record exact issue, staging parent, verification, limitations and review in results.md and Linear. Sole coordinator review per maintainer. A missing or uncertain binding returns no definition. Unconfirmed calls never enter impact. New profile additions must extend the coverage tests. Change scope only with fresh approval.
