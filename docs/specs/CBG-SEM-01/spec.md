# CBG-SEM-01 · Request-scoped semantic navigation

Revision 1 · proposal · [COD-222](https://linear.app/codebasegraph/issue/COD-222). Maintainer owns acceptance. Engineering Decisions approves scope and staging delivery. The coordinator implements and reviews. Sole reviewer limitation applies. Start at staging 1623dc5dc310930dca4278580f18b72210de73ba. The 6.0.0 release differs only in packaging and notes. No promotion or release.

## Decision and architecture

[CBG-TREE-01](../CBG-TREE-01/spec.md) gives agents syntax and removed ontology indexing. A literal match cannot distinguish a shadowed name from a call to an imported function. Provide opt-in semantic reads while keeping existing syntax behavior, setup and disk format unchanged. Follow the [runtime boundaries](../../../knowledge/architecture/graph-runtime.md). The API catalog owns arguments and validation. Graph reads own language rules, traversal, cancellation and evidence. Reuse one leased SyntaxSnapshot and its existing path, tree key and ordinal identities. The MCP adapter presents results only. No background analysis, new storage, language servers, compiler execution, project code execution, network, persisted relations or cross-request caches. Discard request state on exit, error, timeout or cancellation.

## Contract

Expose graph_resolve, graph_references, graph_calls and graph_impact over MCP and corresponding API operations resolve, references, calls and impact. Select one node_id or a repository-relative path with a zero-based UTF-8 byte. Reject mixed inputs, invalid paths, stale IDs and unknown arguments. Return evidence and path-bound locations for the selected generation only. Results describe indexed code, never claim live-source freshness. Unavailable or corrupt snapshots fail closed. Report unsupported syntax, uncertain bindings and incomplete traversal honestly. Dynamic dispatch, build configuration, macro expansion, type inference and runtime monkey patching are outside this model.

Use static lexical rules for simple functions, parameters and local names. Start with Python, then TypeScript and Rust. Resolve supported explicit imports within indexed files only. Distinguish resolved, ambiguous, unresolved, unsupported and candidates. Only proven bindings form confirmed edges. Multiple competing bindings must not collapse to a single guess. Incoming calls and references search only a requested scope (repository-relative directory or file), using candidate discovery followed by binding verification. Outgoing traversal follows direct calls in the selected function. Impact follows reverse call edges and reports potential callers, not guaranteed breakage. Stop cycles. Return complete=false and reasons for partial answers, with files examined. Limit results to 1–1000, default 50. Bound decoded files to 50 by default, depth 1–5 default 1, deadline 500 ms and 32 MiB target for request-specific analysis. Count discovery work too. Check cancellation throughout. No weakening existing codec, response or coordinator limits.

## Execution and acceptance

Each row depends on earlier capabilities. Use red/green tests for behavior and record executed evidence by revision. Exact files and issue links belong in the slice records. No unrelated cleanup or lint suppression.

| Requirement / acceptance | Owner and observable test |
|---|---|
| R1 / A1 [COD-223](https://linear.app/codebasegraph/issue/COD-223) | This directory only. Measure v6 context and literal lookup on a known source and record baseline checks. |
| R2 / A2 | Graph read and syntax API. Python local resolution by byte and ID, nested shadowing, ambiguity, diagnostics, stale IDs, no writes. |
| R3 / A3 | Graph read. Resolve explicit imports and aliases, refuse missing or competing modules, prove bounded reads. |
| R4 / A4 | Graph read and MCP catalog. Expose resolution and direct outgoing calls with evidence. Exercise adapter and API parity. |
| R5 / A5 | Graph read and catalog. Scoped references and incoming calls, reject shadowed candidates and report incomplete coverage. |
| R6 / A6 | Graph read and catalog. Transitive impact, cycle termination, depth and budget behavior. |
| R7 / A7 | Language rules. Exercise TypeScript and Rust lexical bindings, explicit imports and conservative exclusions. |
| R8 / A8 | Integration fixtures and docs. Run workspace tests, MCP checks, lint and timing probes. Compare cold and warm latency, no semantic files, retained syntax behavior and bounded work. |

Run ast-metrics lint on the implementation with zero violations required. Record unmodified full-repository lint separately, including historical failures. No baseline edits, tool exclusions or threshold changes. Initial warm latency objectives in milliseconds are local 10, import 30, outgoing 50, scoped references 150 and impact 500. Measure separately from process startup. Unmeasured platforms remain unqualified.
