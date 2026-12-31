
## COD-234 · Extend lexical resolution and imports to JavaScript and TSX

R1/A1 under [CBG-SEM-02](https://github.com/rabii-chaarani/codebaseGraph/blob/4e887cbb594ab5071ebe19001def563e9a6be74b/docs/specs/CBG-SEM-02/spec.md), approved by Engineering Decisions. Staging 643f7c27d4b958050a539ac77e9add77fc7425ff. Extend existing TS path for JS/TSX and test local, alias, shadow, markup and exclusions. No changes to storage or catalog. Coordinator sole writer and reviewer. Writable graph_read/semantic files lookup.rs, declarations.rs, module_path.rs, candidates.rs, lexical.rs, mod.rs, web.rs, scope_filter.rs, ts_path.rs, typescript.rs, tests/syntax_api.rs, tests/support/semantic/languages.rs, docs/mcp.md and CBG-SEM-02 evidence. Verify grammar red/green, live MCP parity, strict Clippy, fmt, diff and zero scoped lint.

R1/A1. Red missing JavaScript parameter. Green 11 focused units, 8 semantic and 25 API tests including JS and TSX alias, local, shadow, JSX, pattern rejection and actual stdio parity. Strict workspace Clippy, formatting, diff and zero scoped AST Metrics. Reused same-profile named import and traversal rules. Baseline workspace started before edits, results reconciled at R4.

R1/A1 follow-up. Red JSX namespace lookup, escaped switch binding and with statement false edge. Green with switch_body in lex_scan.rs and declarations.rs, markup ancestry up to expression boundaries and excluded dynamic scopes. Member tag control also passed. All 48 targeted tests and strict checks passed.
