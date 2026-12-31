
## COD-234 · Extend lexical resolution and imports to JavaScript and TSX

R1/A1 under [CBG-SEM-02](https://github.com/rabii-chaarani/codebaseGraph/blob/4e887cbb594ab5071ebe19001def563e9a6be74b/docs/specs/CBG-SEM-02/spec.md), approved by Engineering Decisions. Staging 643f7c27d4b958050a539ac77e9add77fc7425ff. Extend existing TS path for JS/TSX and test local, alias, shadow, markup and exclusions. No changes to storage or catalog. Coordinator sole writer and reviewer. Writable graph_read/semantic files lookup.rs, declarations.rs, module_path.rs, candidates.rs, lexical.rs, mod.rs, web.rs, scope_filter.rs, ts_path.rs, typescript.rs, tests/syntax_api.rs, tests/support/semantic/languages.rs, docs/mcp.md and CBG-SEM-02 evidence. Verify grammar red/green, live MCP parity, strict Clippy, fmt, diff and zero scoped lint.

R1/A1. Red missing JavaScript parameter. Green 11 focused units, 8 semantic and 25 API tests including JS and TSX alias, local, shadow, JSX, pattern rejection and actual stdio parity. Strict workspace Clippy, formatting, diff and zero scoped AST Metrics. Reused same-profile named import and traversal rules. Baseline workspace started before edits, results reconciled at R4.

R1/A1 follow-up. Red JSX namespace lookup, escaped switch binding and with statement false edge. Green with switch_body in lex_scan.rs and declarations.rs, markup ancestry up to expression boundaries and excluded dynamic scopes. Member tag control also passed. All 48 targeted tests and strict checks passed.

## COD-235 · Resolve functions, parameters and locals in Go, C and C++

R2/A2 under [CBG-SEM-02](https://github.com/rabii-chaarani/codebaseGraph/blob/4e887cbb594ab5071ebe19001def563e9a6be74b/docs/specs/CBG-SEM-02/spec.md), approved by Engineering Decisions. Staging d25e539c8371856c9102c37dc74fc62b7b66db39. Use same-file declarations, direct calls and simple local and parameter roles. Require negative tests for indirect and shadowed calls and unsupported scopes. Coordinator sole writer and reviewer. Writable graph_read/semantic files mod.rs, function.rs, lookup.rs, lexical.rs, lex_scan.rs, rust_scope.rs, scope_filter.rs, systems/*.rs, tests/syntax_api.rs, tests/support/semantic/languages.rs, docs/mcp.md and CBG-SEM-02 evidence. Verify grammar red/green, live MCP parity, strict Clippy, fmt, diff and zero scoped lint.

R2/A2. Red missing parameter and C declarator selection, then confirmed a Go conditional initializer leaked. Green 11 units, 8 semantic, 33 API including all three grammars, both call directions, transitive impact, overloaded and indirect exclusions and Go if, for and switch boundaries. Live stdio, strict Clippy, fmt, diff and zero scoped AST passed. Same-file proof only.

R2 follow-up. Red a later call resolved to a function-pointer type parameter from sizeof. Green on direct signature ownership with C and C++ outward binding, incoming, impact and reference parity. All 53 focused tests passed and strict checks remain clean. Initial Linux workspace baseline 1,905 passed, 0 failures, four existing ignores over 35 harnesses.

## COD-236 · Trace Fortran procedures and named WebAssembly text instructions

R3/A3 under [CBG-SEM-02](https://github.com/rabii-chaarani/codebaseGraph/blob/4e887cbb594ab5071ebe19001def563e9a6be74b/docs/specs/CBG-SEM-02/spec.md), approved by Engineering Decisions. Staging 97f48aa53ffbffc6edc1e90a394d56c8c1bc268f. Fortran top-level procedures and WAT named functions and locals, call ownership and exclusions. Same-file proof only. Coordinator sole writer and reviewer. Writable graph_read/semantic files mod.rs, lookup.rs, function.rs, caller.rs, body.rs, outgoing.rs, visit.rs, inspect.rs, scope_filter.rs, discovery.rs, procedures/*.rs, tests/syntax_api.rs, tests/support/semantic/languages.rs, docs/mcp.md and CBG-SEM-02 evidence. Verify grammar red/green, live MCP parity, strict Clippy, fmt, diff and zero scoped lint.

R3/A3. Red no procedure selection or parameter binding. Green 58 tests (11 units, 8 semantic, 39 API) including mixed-case Fortran subroutine and expression calls, array exclusion, WAT local and function namespaces, folded and flat calls, partial numeric and indirect results, transitive impact and live stdio. Strict Clippy, fmt, diff and scoped zero passed. Reused shared traversal with grammar-specific operand selection.

R3 follow-up. Reproduced an explicit intrinsic incorrectly resolving to an external procedure and a WAT comment hiding a call target. Conservative modifier handling and comment-aware operand selection pass all 60 targeted tests including lookup, both traversal directions, folded and flat WAT and impact. Strict checks passed.

R3 follow-up. Red implicit ABS incorrectly linked to same-file external function. Green 61 targeted tests including ABS and RANDOM_NUMBER, reverse lookup and impact. Strict Clippy, fmt, diff and scoped AST lint passed.
