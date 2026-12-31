# CBG-SEM-01 · verification

## A2 · COD-224

Linux x86_64 at 506147ae2f372a6fa14c413861e18bee82eceaaa with unchanged product bytes from staging 1623dc5d. Before coding, CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2 CARGO_PROFILE_TEST_DEBUG=0 cargo test --offline --locked --workspace --no-fail-fast passed 1,873 tests in 34 harnesses with four existing ignores (two external producer fixtures, two subprocess helpers).

At c552987e38f2272f92c4c1f05d94f37555320d45, src/api/graph_read/semantic supplies resolve_symbol on the leased generation. Tests in tests/semantic.rs first failed to compile for the absent API. Against an unresolved-only response all three tests failed for missing definitions, completeness and ambiguity. After the lexical walk they passed. A further red test reproduced a false parameter match in a return annotation. Type syntax now returns unsupported.

Final checks with the same Cargo settings passed cargo test --offline --locked --lib graph_read::semantic (2), cargo test --offline --locked --test semantic --test syntax_api (4 plus 1), strict workspace all-targets all-features Clippy, formatting and diff checks. Fixtures compare all stored file paths and contents before and after lookup. Cancellation and budget tests check the local guards. The 32 MiB accounting covers retained nodes and preview buffers after the independently bounded v6 decode. No peak RSS or end-to-end deadline guarantee. Unsupported constructs in the same scope can conservatively suppress answers.

AST Metrics 0.44.0 reported zero on ast-metrics lint src/api/graph_read/semantic src/api/mod.rs src/api/graph_read.rs tests/semantic.rs tests/support/semantic. Repository-wide ast-metrics lint returned 1 with exactly the same 472 findings, identical output apart from timestamp. Sole coordinator reviewed the diff against the scope and checked request lifetime, path and key validation, lexical boundaries, cancellation and conservative fallbacks. Hosted checks and platform qualification remain separate.

The initial approval hold on #838 identified a nested default expression binding in the enclosing function. The regression at d4446bd9e9e13077b0b9d1437fed9ceb859b8f78 returned Resolved for a module name shadowed by a walrus in the nested header. eligibility.rs now rejects this header while skipping nested bodies as before. The same suite passed including the new regression and sibling isolation control, with strict Clippy, formatting, scoped zero violations and identical root lint results.

## A3 · COD-225

Against 6a13c17740dd6eb42eb08d7fc498c6a53b8f76fd. A3 in graph_read/semantic handles one unconditional module-level import, optional alias and one direct binding. Two red tests returned Unsupported for plain imports and missing modules. A later regression reproduced a false positive for a conditional import. All eight integration tests, syntax API parity and both budget and cancellation tests passed after the fixes using A2 commands. Includes ambiguity, package, cycle, shadowing, unchanged bytes and two-file checks. Strict Clippy, formatting and scoped lint passed, full lint identical 472. No support for re-exports or dynamic search paths.

## A4 · COD-226

Against 49e31b4eec0aae26a3be7044d506e7c7b84623de. A4a. Red exact catalog expected graph_resolve but received seven tools. Added resolve via syntax/catalog, validate and read with one generation and shared read routing. Additive fixture and installer checks. All 46 affected library tests (graph_read::semantic, MCP, install verification, API core, syntax, coordinator dispatch), 8 semantic integration and 1 syntax API/real stdio parity tests passed. Reject invalid and mixed selectors. Unchanged strict Clippy, formatting and scoped lint passed. Full lint drops from 472 to 469 with no new findings. No CLI command, build or storage change.

## A5 · COD-227

Against b696470617b4ba3595410b89cd7474aa19b2d4cb. R4/A4b. Missing calls operation and catalog failed 3 tests initially. Fixed a separate red regression where a file budget cutoff looked like an unknown call. On the final tree 46 affected units, 8 semantic and 3 syntax API/stdio integration tests passed. Covers alias calls, cycles, multiple sites, depth and limits, unknown calls, nested body isolation, one decoded copy per request and selector validation. Strict Clippy, fmt and scoped lint clean. Root lint 469 unchanged. Implementation in graph_read/semantic, catalog and read/traversal. No incoming support yet.

## A6 · COD-228

Against 086af449a64e149f46bb13bffb6c9e86c93aa877. R5/A5. Added scoped graph_references and incoming graph_calls, verifying full resolved IDs in the same generation. Red missing API, direction and tool catalog. An intermediate missing Rust import was fixed. A separate false positive for incoming calls to an assigned variable was reproduced and corrected. Final Linux 46 affected units, 8 semantic integrations and 6 syntax API integrations including real stdio passed. Strict Clippy, formatting and scoped lint clean. Full tree 469 pre-existing findings. Explicit scope only, supported bare names only, no persistent index.

A5 review regressions on #842. With a two-file cap an unrelated Rust file consumed a decode and blocked the only Python caller. With a one-item limit two unsupported imports yielded three issues. Both tests failed first. Filter by indexed profile before loading, stop before further coverage work and indicate truncation separately. Final checks passed 46 affected unit, 8 semantic and 8 API tests including real stdio. Formatting, strict Clippy and scoped lint passed. Root lint 469.

## A7 · COD-229

Against a84d6a27db999a35fe269be4c4ddea2f604a7ebd. R6/A6. Red missing impact operation. Green 46 targeted units, 8 semantic and 9 API tests including live MCP parity, cycles, repeats, depth, limits and required scope. Strict workspace Clippy, formatting, diff and zero scoped AST violations. Root 469 vs 472 baseline. Reviewed BFS ordering and origin exclusion.

## A8 · COD-230

Against 65c033e7c6f5dd2c04cac970c9fe289947835446. R7/A7a. Red missing parameter and competing module results, then false call through nested var. Green 46 units, 8 semantic and 12 API tests including alias, shadow, span exclusions and MCP parity. Strict workspace Clippy, fmt, diff and zero scoped AST violations. Root 469 pre-existing. Reviewed scope and snapshot-only proof.

COD-230 follow-up. Reproduced false parameter resolution across sibling arrow, expression and signature boundaries and false edges for nested default arguments. Direct parameter ownership and separate TS header handling pass 46 units, 8 semantic and 14 API tests. Strict Clippy, fmt, diff and scoped lint green. Full lint 469.

## A9 · COD-231

Against 5415d82a5e51a7b87e5e12f0abe909d9b67e74ac. R7/A7b. Red unbound parameters, missing let and module ambiguity, then raw shadow false edge. Green 46 units, 8 semantic and 18 API tests including initializer visibility, closure and pattern exclusions, private and conditional exports, alias calls, reverse and MCP parity. Strict workspace Clippy, fmt, diff and zero scoped AST violations. Root 469 existing. Reviewed scope ownership, paths and absence of new storage.

COD-231 follow-up. Red reproduced confirmed deferred calls, uninitialized let and enum variant false references. Green after excluding deferred scopes in lookup, requiring let value and excluding enum declarations from usages. Final 46 units, 8 semantic and 21 API tests, strict workspace Clippy, fmt, diff, scoped zero and root 469. Early aggregate run interrupted on superseded code. Full reconciliation at A8.

## Integrated qualification · R8/A8 · COD-232

The contract's acceptance IDs govern. Earlier entries with sequential headings and approval links use the delivery number after A4 was split. This mapping preserves those records.

| Contract | Delivery | Issue | Staging PR | Verified squash |
|---|---|---|---|---|
| A1 | D01 | [COD-223](https://linear.app/codebasegraph/issue/COD-223) | [#837](https://github.com/rabii-chaarani/codebaseGraph/pull/837) | `506147ae2f372a6fa14c413861e18bee82eceaaa` |
| A2 | D02 | [COD-224](https://linear.app/codebasegraph/issue/COD-224) | [#838](https://github.com/rabii-chaarani/codebaseGraph/pull/838) | `6a13c17740dd6eb42eb08d7fc498c6a53b8f76fd` |
| A3 | D03 | [COD-225](https://linear.app/codebasegraph/issue/COD-225) | [#839](https://github.com/rabii-chaarani/codebaseGraph/pull/839) | `49e31b4eec0aae26a3be7044d506e7c7b84623de` |
| A4 resolve | D04 | [COD-226](https://linear.app/codebasegraph/issue/COD-226) | [#840](https://github.com/rabii-chaarani/codebaseGraph/pull/840) | `b696470617b4ba3595410b89cd7474aa19b2d4cb` |
| A4 calls | D05 | [COD-227](https://linear.app/codebasegraph/issue/COD-227) | [#841](https://github.com/rabii-chaarani/codebaseGraph/pull/841) | `086af449a64e149f46bb13bffb6c9e86c93aa877` |
| A5 | D06 | [COD-228](https://linear.app/codebasegraph/issue/COD-228) | [#842](https://github.com/rabii-chaarani/codebaseGraph/pull/842) | `a84d6a27db999a35fe269be4c4ddea2f604a7ebd` |
| A6 | D07 | [COD-229](https://linear.app/codebasegraph/issue/COD-229) | [#843](https://github.com/rabii-chaarani/codebaseGraph/pull/843) | `65c033e7c6f5dd2c04cac970c9fe289947835446` |
| A7 TypeScript | D08 | [COD-230](https://linear.app/codebasegraph/issue/COD-230) | [#844](https://github.com/rabii-chaarani/codebaseGraph/pull/844) | `5415d82a5e51a7b87e5e12f0abe909d9b67e74ac` |
| A7 Rust | D09 | [COD-231](https://linear.app/codebasegraph/issue/COD-231) | [#845](https://github.com/rabii-chaarani/codebaseGraph/pull/845) | `8f9ae32d923d98327e2355fe562c13e5091fe71b` |
| A8 | D10 | [COD-232](https://linear.app/codebasegraph/issue/COD-232) | See issue | Verification only |

### Local API measurements

At d14932c5d1604e56f2c21b439112f8e97531efb1, Linux x86_64, Rust 1.98.1, unoptimized test profile. Reproduce with `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2 CARGO_PROFILE_TEST_DEBUG=0 cargo test --offline --locked --test syntax_api transient_operations -- --nocapture`. The fixture seeds three small indexed Python files. No live project code runs. First means first call for that case in the same process after indexing. The OS page cache was not flushed. Each sample includes API dispatch, snapshot acquisition and the typed response. Process startup, indexing, verification and stdio are outside the timer.

| Operation | Files examined | First µs | Warm median µs | Warm p95 µs | Warm max µs | Objective ms | Warm misses |
|---|---:|---:|---:|---:|---:|---:|---:|
| Local | 1 | 1541 | 824 | 1633 | 1660 | 10 | 0/20 |
| Import | 2 | 1770 | 1146 | 1802 | 1810 | 30 | 0/20 |
| Outgoing | 2 | 1562 | 1330 | 2280 | 2795 | 50 | 0/20 |
| References | 2 | 1073 | 1093 | 1577 | 1691 | 150 | 0/20 |
| Impact | 2 | 1291 | 1164 | 1609 | 3009 | 500 | 0/20 |

All 105 responses were complete and matched the expected evidence, generation and file count. The fixture compared the full path inventory and file bytes after each case against the initial tree. It found no persistent change. This does not measure transient system calls, peak RSS, cold disk latency or performance on large projects. Reverse queries used a single file as their scope. Larger scopes can hit budgets and return partial results.

### Integrated checks

On d14932c5d1604e56f2c21b439112f8e97531efb1 with the same profile environment as above, `cargo test --offline --locked --workspace --no-fail-fast` passed 1,904 with zero failures in 35 harnesses, including the real stdio syntax_contract test. Four existing ignores remain. Two require separately generated synthetic public-producer fixtures and two are subprocess helpers exercised by their parent tests. The earlier interrupted run on superseded Rust code is excluded. No ignored tests were added.

Passed `cargo fmt --all -- --check`, `git diff 1623dc5d --check` and `cargo clippy --offline --workspace --all-targets --all-features --locked --message-format short -- -D warnings -D unused -D unreachable-code`. The command `git diff --name-only 1623dc5d HEAD -- '*.rs' | xargs ast-metrics lint` returned zero violations on the 75 changed Rust paths under the original repository policy, which exempts tests from requirements. Unscoped `ast-metrics lint` still fails with 469 existing findings. The full report diff removed only the three prior complexity findings in the syntax catalog, read and validate modules. No lint policy or baseline changed.

Sole coordinator reviewed catalog, snapshot ownership, bounded traversal, conservative language exclusions and the regression evidence. Engineering Decisions approved each preceding staging squash. All nine preceding PRs were checked for unresolved threads. Independent human review, hosted main CI and native platforms beyond Linux remain unqualified. No release, migration or semantic index is required for staging verification.

## Delivery 10 · COD-232

Against 8f9ae32d923d98327e2355fe562c13e5091fe71b. R8/A8. Tested d14932c5d1604e56f2c21b439112f8e97531efb1. Full Linux workspace 1,904 passed, zero failed, four existing ignores. Actual MCP parity, strict workspace Clippy, fmt and diff passed. Changed Rust paths zero AST Metrics violations. Root still 469 vs 472 baseline. All 105 fixture reads complete, same generation and unchanged files. No warm objective misses on the three-file fixture. Verification and evidence only.

## Promotion follow-up · COD-222 R5/R7

Engineering Decisions approved the bounded #847 shorthand correction on 3dbe1d50638d8a68bd27cb872aa2a47bf1b2bf4a under typescript.md at 4d7a46f5327af2cffb068203e9c5c2b15fe446e7. The original Linux workspace baseline is above. The new shorthand_property_reads_follow_the_value_binding test returned zero references with complete=true instead of two. Sharing the identifier predicate between inspect.rs and binding.rs admits shorthand value uses to lexical verification. The test now verifies exact direct and aliased sites while excluding shadowed names and explicit keys. Green on Linux with 11 targeted units, 8 semantic tests, 23 syntax API tests including stdio parity, strict workspace Clippy, formatting, diff checks and zero scoped AST Metrics findings. Hosted main checks apply to the updated promotion.

## Native smoke compatibility · COD-222 R4–R8

Engineering Decisions approved updating the native catalog check and fixture on 25f18812acb020f194a090e76663f0541dea8815 under contract 63326baa9ec195c0ee34986ec60310e0476ee9f1. Both native builds in run 52922901190 rejected the correct eleven-tool response because xtask still required seven. Baseline 206 xtask tests passed. Changing the fixture first produced two failures for rejecting eleven and accepting seven. The corrected sorted equality check passes all 206 xtask tests, including missing, additional, duplicate and retired names. Linux xtask smoke-artifact against the local debug codebase-graph binary passed, as did workspace strict Clippy, fmt, diff and scoped AST Metrics. No change to workflow, release policy or runtime.
