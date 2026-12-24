# COD-154 · Parser decision and evidence

## Integrated decision

Under the [maintainer delegation](https://linear.app/codebasegraph/issue/COD-153#comment-958e1523-3635-4fc9-84e2-5df456e3a699)
the engineering_decisions agent approved docs/specs/CBG-TREE-01/parser.md
at 74676a6e3d67c941c1aca0edfdbddaa97d07d964 against dev
4bde8e78552887961d94bffe13c7064c434a701b for
[COD-154](https://linear.app/codebasegraph/issue/COD-154).
The approved scope is R2/A2, the parser-owned named tree, narrow Rust
re-exports, grammar registry, tests and records listed in the brief.
The agent verified the earlier parser source matches the integrated
trial. Merge requires the separate decision after hosted checks.

## Local preparation history

The maintainer delegated engineering approvals in the
[COD-153 decision](https://linear.app/codebasegraph/issue/COD-153#comment-958e1523-3635-4fc9-84e2-5df456e3a699).
The engineering_decisions agent approved docs/specs/CBG-TREE-01/parser.md
at 20dc05a996f591aca3a1907219b8e764197a0094 against dev
466d6faa6153fac24e1f742a39a88af7b662481d under contract
70048a8310b085229bc80a3e6bb054584d42d6f4. This includes the additive
public Rust parser function and value re-exports. Limit size rejection to
native representation bounds. Keep existing extraction and tests intact.
Local preparation only until COD-153 integrates.

The same delegate approved one further owned path,
src/parser/tree_sitter/projection.rs, to isolate native node and
diagnostic conversion from cursor navigation and API data definitions.
No change to scope, contracts or lint settings.
