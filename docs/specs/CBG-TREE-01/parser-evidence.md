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

## Local R2 and A2 verification

The Linux x86-64 source candidate is e7b24443950f6a429ddbaaefed54df1184cd4840.
Use Rust 1.98.1 and the D01 extension staging instructions from
[the baseline](https://github.com/rabii-chaarani/codebaseGraph/blob/220fbb11aa9dc804ab2f5eef6813ab2cd20dd08b/docs/specs/CBG-TREE-01/baseline.md).
The available graph describes a different checkout. Confirmed callers
and exports in the pinned source. The named entry point is additive.
Existing extraction and catalog consumers share the ordered descriptor.
No CLI, storage, query or migration path consumes the new value yet.

The initial differential suite failed with E0432 for missing NamedTree
and parse_named_tree. On 3f2e11d6d2429390bfccc3953d3f9fc779ebe6af
the six new cases and fourteen existing parser tests passed. Independent
review found an explicit Markdown or MDX request could match a supported
grammar package. The new conflicting-package case reproduced this with
Rust before the entry point rejected those two language names. The final
21 parser tests and both library suites (501 and 10 tests) passed.

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
export CARGO_TARGET_DIR=/workspace/scratch/tree6-parser-target
cargo test --locked --lib parser::
cargo test --locked --workspace --lib --no-fail-fast -j 3
cargo build --locked --lib
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings -D dead_code -D unused_imports -D unreachable_code
git diff --check 466d6faa6153fac24e1f742a39a88af7b662481d
ast-metrics lint --config "$SUPPLIED_AST_METRICS_CONFIG" .
jscpd --gitignore --silent --reporters json --output "$REPORT_DIR" .
```

Formatting, Clippy and whitespace passed. The supplied AST configuration
reported 1,269 inherited findings against 1,272 on dev. There were no
new or changed findings. The three in src/parser/mod.rs match the base,
where the only change is visibility on the module declaration. The
existing inline tests are unchanged. Three findings in tree_sitter.rs
were eliminated. All 227 duplicate pairs (4,684 lines) match the base.
Caller inspection and strict unused and unreachable checks found no
retired code left by the registry consolidation.

An independent downstream Rust client compared all node and missing-token
fields with native traversal on 46 inputs. These included all grammars,
aliases, package precedence, errors, CRLF, non-ASCII input, 3,500 levels
of nesting and 8,000 arguments. All matched. Eight explicit Markdown/MDX
requests with Rust, JavaScript, TypeScript and WAT packages were rejected.
The u32 input limit was inspected without allocating a 4 GiB fixture.
The linked library SHA-256 was
`4c39bacb7f8dafdc4c63a2ef9d57cbac0c9d921a3df64312aff8bc53beb77b62`.

| Arguments | Reused native parser, median ms | Public parse and owned projection, median ms |
| --- | ---: | ---: |
| 1,000 | 6.615 | 9.515 |
| 4,000 | 27.422 | 45.371 |
| 8,000 | 56.819 | 83.083 |

These 21-sample measurements include parser construction on the public
path. They are unoptimized observations under shared load. They establish
neither a performance improvement nor release qualification.

The full `cargo test --locked --workspace --no-fail-fast -j 3` on
3f2e11d recorded 910 passes, six lifecycle failures and two pre-existing
ignored fixtures. All six matched the exact D01 refresh_recovery_process
failures and passed on exact reruns with the D01 Linux subreaper.
An earlier build was stopped during the lint revision and excluded from
these counts. After the document-format fix the affected library tests,
independent client, formatting, Clippy and quality checks ran again.
The process binaries do not call this new public API. Their results
are from 3f2e11d, with no claim of an all-green final workspace invocation.
The subsequent integrated run is recorded below.

The AST configuration supplied to this checkout has SHA-256
`d1afa12b4710766ca21dba7638900b7f6af1ace016833e79e8b417107966d251`.

## Integrated checks

Commit 1198f7861ce5fc3eead4b744f8cb409ddef567c5 contains the same
application and test bytes as the local parser candidate and the lockfile
from merged dev. The local compatibility checkout used PR 805 at
97060a46fce1fc2cea8093aba305cc1bbd54a5e1 plus the parser source.
The PR 805 tree matches its squash commit exactly.

The full Linux run using the documented extension staging and child
subreaper reported 917 passes, zero failures and two existing ignored
subprocess helpers. The downstream Rust comparison passed 46 fixtures
and all eight conflicting Markdown/MDX profiles. The input over 4 GiB
remains a static check. Use the same Cargo environment as above.

```sh
python3 /tmp/tree6-reap.py cargo test --locked --offline --workspace --no-fail-fast -j 3
cargo test --locked --offline --lib parser::
cargo fmt --all -- --check
cargo clippy --offline --locked --workspace --all-targets --all-features -- -D warnings -D dead_code -D unused_imports -D unreachable_code
git diff --check 4bde8e78552887961d94bffe13c7064c434a701b
```

Hosted results and the final review are tracked on COD-154. No storage
or transport behavior changes in this slice.
