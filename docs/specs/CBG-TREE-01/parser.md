# COD-154 · Iterative named trees

D02 implements only R2/A2 of the [approved contract](https://github.com/rabii-chaarani/codebaseGraph/blob/70048a8310b085229bc80a3e6bb054584d42d6f4/docs/specs/CBG-TREE-01/spec.md).
The integrated baseline is dev 4bde8e78552887961d94bffe13c7064c434a701b
from [PR 805](https://github.com/rabii-chaarani/codebaseGraph/pull/805).
The local preparation baseline was 466d6faa6153fac24e1f742a39a88af7b662481d.
Only the approved dependency resolution and documentation changed between them.
No existing test edits, persistence, CLI, MCP,
migration, dependency changes or removal of legacy extraction.

The coordinator owns this brief, parser-evidence.md in this directory,
src/api/mod.rs (re-export only), src/parser/mod.rs (visibility only),
src/parser/tree_sitter.rs and new modules under src/parser/tree_sitter/
(grammar.rs, named.rs, projection.rs, traversal.rs, tests.rs,
tests/comparison.rs and tests/grammars.rs).
Expose parse_named_tree(&str, &LanguageProfile) returning
Result<NamedTree, NativeError> and parser-owned value types through api.
Use the same ordered grammar descriptor for native parsing and catalog
metadata. Preserve legacy aliases, TSX precedence and failure categories.
Reject unsupported grammars and oversized inputs before native parsing.
Keep borrowed grammar names, byte and one-based line spans, exclusive
subtree bounds, direct field and raw child position, retained sibling
position and separate anonymous missing tokens. Bound leaf previews to
160 scalars. The codec owns interning and persisted identity in D03.

Add failing tests first. Compare each grammar with an independent native
walk including malformed syntax, missing tokens, Unicode, CRLF, empty,
anonymous siblings, JSX, TSX and deep inputs. Verify existing extraction,
workspace tests, formatting, strict Clippy, changed AST metrics, repository
jscpd and caller/dead code checks. Record failures and independent evidence.
Require fresh final review and integration of D01 before PR handoff.
