# COD-162 · R10 / A10 qualification

[Contract](spec.md) · [Scope and correction](qualification.md) · [Decisions](qualification-approval.md) · [Raw measurements and review](qualification-data.json.gz) · [Linear](https://linear.app/codebasegraph/issue/COD-162)

## Linux measurements

The D01 Direct fixture uses eight Rust files with 16 functions each. The whole-fixture cohort includes the same source plus a short Markdown file. These are synthetic fixtures. Do not extrapolate absolute costs to a large repository. Both generations used identical options and inputs within each comparison. The syntax engine excludes Markdown and retains all eight Rust files. Native query times are separate from offline navigation.

Cold allocation fell by 99.79% for Rust only and 99.80% for the mixed fixture. Cold wall time fell by 98.45% and 98.78% respectively. Additional sampled peak fell by more than 99% in every median comparison. Even immediately after migration, the total fell by at least 91% compared with the fresh predecessor store. All six navigation p95 values were below 100 ms. These Linux fixture results satisfy the numerical targets. They do not qualify other platforms or predict the latency of a first upgrade in production.

Each row shows the median of three runs, control → syntax. Time is wall seconds including polling. Bytes count allocated file blocks once per device and inode. Peak is sampled and additional peak subtracts the starting allocation. Rows include scratch under the state root, complete retained state and observed open deleted files. The controls for migration run the original unchanged build against a fresh store of the named version. The candidate performs an automatic migration on its own freshly generated store. A migration is much slower than a fresh syntax build because the lifecycle owner verifies the legacy association before retirement. The 30% latency requirement applies to cold indexing.

### Rust only

| Operation | Seconds | Final bytes | Peak bytes | Additional bytes |
|---|---:|---:|---:|---:|
| Cold | 49.826 → 0.773 | 48,644,096 → 102,400 | 48,975,872 → 229,376 | 48,975,872 → 229,376 |
| No-op | 45.972 → 0.653 | 52,637,696 → 102,400 | 84,561,920 → 229,376 | 35,917,824 → 126,976 |
| Edit | 51.837 → 0.668 | 57,057,280 → 114,688 | 89,276,416 → 237,568 | 36,638,720 → 135,168 |
| Rename | 45.813 → 0.629 | 61,575,168 → 122,880 | 93,884,416 → 249,856 | 36,827,136 → 135,168 |
| Delete | 49.814 → 0.669 | 63,209,472 → 131,072 | 95,723,520 → 258,048 | 34,148,352 → 135,168 |
| Replace | 50.640 → 0.667 | 68,308,992 → 131,072 | 99,229,696 → 253,952 | 36,020,224 → 122,880 |
| 5.2.0 migration | 46.085 → 167.764 | 52,637,696 → 4,235,264 | 84,561,920 → 48,746,496 | 35,917,824 → 102,400 |
| 4.2.1 migration | 50.506 → 166.647 | 52,637,696 → 4,235,264 | 84,561,920 → 48,742,400 | 35,917,824 → 98,304 |

Navigation p95 in ms was 77.06, 57.09, 46.94.
First native query in ms was 328.27, 87.24, 36.26.
Warm native query p95 in ms was 107.99, 136.01, 74.88.

### Rust and Markdown

| Operation | Seconds | Final bytes | Peak bytes | Additional bytes |
|---|---:|---:|---:|---:|
| Cold | 63.627 → 0.778 | 51,179,520 → 102,400 | 51,179,520 → 225,280 | 51,179,520 → 225,280 |
| No-op | 55.069 → 0.998 | 55,279,616 → 102,400 | 87,879,680 → 225,280 | 36,700,160 → 122,880 |
| Edit | 58.266 → 0.790 | 59,793,408 → 114,688 | 92,688,384 → 241,664 | 37,408,768 → 139,264 |
| Rename | 59.919 → 0.758 | 64,393,216 → 122,880 | 97,374,208 → 249,856 | 37,580,800 → 135,168 |
| Delete | 56.980 → 0.892 | 66,162,688 → 131,072 | 99,319,808 → 258,048 | 34,926,592 → 135,168 |
| Replace | 61.709 → 0.713 | 71,385,088 → 131,072 | 102,977,536 → 258,048 | 36,806,656 → 126,976 |
| 5.2.0 migration | 50.678 → 170.606 | 55,279,616 → 4,358,144 | 87,875,584 → 51,281,920 | 36,696,064 → 102,400 |
| 4.2.1 migration | 62.312 → 154.330 | 55,279,616 → 4,358,144 | 87,875,584 → 51,269,632 | 36,696,064 → 90,112 |

Navigation p95 in ms was 25.19, 60.93, 67.51.
First native query in ms was 44.08, 34.21, 44.61.
Warm native query p95 in ms was 159.67, 69.11, 89.35.


## What failed and what changed

The first default migration left about 40.8 MB from a 48.6 MB Rust-only store. Both old producers wrote six search files. D09 treated any companion as a reason to defer disposal. The failure persisted across 40 authorized attempts per fixture. In a separate disposable diagnostic only, moving the six files aside allowed pair retirement but left 8.56 MB including validated cache. This diagnostic cannot qualify storage.

The corrected lifecycle recognizes the complete six-file layout and leaves all six intact. It still refuses partial sets, aliases, unsafe types, live journals and held readers. It checks the current syntax generation, writer, registration, locks and predecessor before unlinking the proven database and manifest. Only after durable retirement can it reuse the bounded, in-memory certificates for this attempt. Each partition requires current rooted identity, a single link, the original stamp, matching SHA-256, a fresh successor check and continuing exclusive authority. No recursive deletion. Foreign siblings and unverifiable leftovers survive. Interruption can strand payloads when proof is lost. A later run cannot use an old in-memory certificate. Cleanup may still report pending for retained staging and unknown files. The report includes those bytes, including the protected search files, in all totals.

The coordinator reviewed the integrated change against main and the correction against staging. Key risks were losing a changed cache, treating a sidecar name as disposal authority, and publishing across protected readers. The fail-closed checks above and the interruption, replacement and reader tests cover those paths. No new production dependencies or public interfaces. Independent final review was unavailable under the maintainer's sole-execution direction. Engineering Decisions approved this review basis with separately executed checks and hosted CI.

## Reproduction and limits

- Use Linux x86-64, the recorded overlay filesystem, Python 3.12 and the Rust version in the raw header. Build each pinned checkout separately with `CARGO_INCREMENTAL=0 cargo build --offline --locked --bin codebase-graph -j 2`. The v4.2.1 checkout first needed `cargo fetch --locked --target x86_64-unknown-linux-gnu` for cc and find-msvc-tools. Debug profile, default features, Tree-sitter 0.25.10 and Rust grammar 0.24.2 on the candidate. Each Cargo.lock freezes grammar inputs. The package still reports 5.2.1. The storage format is syntax-v6. No release version was assigned.
- Use `python3 -B -m unittest test_qualify test_navigation`, `python3 -B qualify.py /absolute/5.2.0 /absolute/syntax /absolute/4.2.1` and `python3 -B navigation.py /absolute/syntax` from this directory. Controls are 570d0cd234b8e3d8b3c20e4775965a7ae261b49e and 53c8555f78102846fa4e3f4486543d52e04574c4. D09 control ce0ba47402533b543ffdbfe567872e4ff40135b6. Corrected production source is 03666f8ad29eab3fc93f2a19c3d4e0bf09bff540 with test-only changes through 86bf227dba8ae8d4bf68fc770df00f9834aeeb7e. Executable digests, stage inputs, full command lines, resource counters, reports, failure logs and sampling gaps are in the compressed JSON.
- Initial controls and the D09 candidate ran in alternating order. After the defect, the corrected rerun used the same measurement functions. Fresh control repetitions restore control-first, syntax-first, control-first ordering per scenario. Scheduling was based on completion order, never performance rank. All trials are retained. CPU is wait4 user plus system seconds, RSS is ru_maxrss in KiB and reported writes use ru_oublock × 512. These process counters include waited descendants and do not measure simultaneous aggregate RSS. Shared runner load, concurrent suites, coarse scheduling, inaccessible process descriptors, short-lived files and reporting overhead limit precision. Peaks are observed lower bounds. The fixture excludes directory metadata, logs outside the store and external caches, consistent with D01.
- Disconnect the indexed Rust file and require all 16 offline results unchanged. The default limit initially returned three. The explicit limit of 100 covers the full file. Compare every capture to the frozen source and its containing node. Each of six fresh stdio processes uses refresh off, one navigation warm-up and 100 calls, then one cold query and 100 warm queries. P95 is nearest rank 95. The full suite also exercises a direct tree walk, stale or missing source, interrupted execution, expired deadlines and unreadable input.
- Harness red tests found the missing modules and missing descriptor-gap handling. The first sampler aborted on a disappearing process descriptor. The corrected sampler records permission gaps and keeps the trial. Eight harness tests passed. The new Direct regression failed before the fix at the complete companion set. All 13 lifecycle tests passed after the fix, including a changed cache after pair retirement. A fixture extraction briefly failed compilation due to a missing local binding. After correction all 13 passed again.

## Quality checks and scope

Linux ran `CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 cargo test --offline --locked --workspace --no-fail-fast -j 2` with serial test harnesses. The D09 baseline passed 1,860 checks. The first corrected run passed 1,861 with one failure. The startup-lock contention fixture timed out at 60 seconds while a subsequent poll reported worker workspace recovery pending. Its current generation was readable but readiness was blocked. Three exact repetitions of the original test binary passed. The test and timeout are unchanged. The unchanged full workspace rerun passed 1,862 checks across 34 harnesses with zero failures and four ignored. This remains a timing risk. Two ignored public producer oracles require separately generated synthetic producer187 data. Two ignored subprocess helpers are invoked by their parents.

Strict workspace Clippy with all targets/features, `-D warnings -D unused -D unreachable-code`, formatting, diff, workflow checks, source release gate, crate size check and both artifact smokes passed. `cargo audit --no-fetch` used the locally installed audit binary after an initial PATH miss. The local database reported four allowed warnings, including the yanked pin-project-lite. Root and wiki archives packaged locally with --locked --offline --no-verify and the local root patch for the wiki. Sizes were 1,850,620 and 169,241 bytes. No publication. Hosted checks remain separate.

Against main cbf92991364f710e8d06c2a94a0ec857ebf15e9e, jscpd found no new Rust clones. AST Metrics exited 0 with gate passed but flagged 103 high and 521 other regressions alongside 62 improvements. The archive contains the full JSON, a classification aligned by finding index and an exception note for each flagged method. All 624 are accounted for.

| Findings | Disposition |
|---|---|
| 418 vendored | Imported Zstandard implementation. Keep upstream behavior and its tests. |
| 5 outside changed paths | Four incoming dependency counts and one repository-wide cross-community warning. No changes to those files. |
| 156 file/module | Aggregate size, maintainability, complexity, coupling and predicted bugs across the changed non-vendor modules. Preserve ownership boundaries. |
| 43 function complexity | 34 new, nine increased. Lifecycle checks protect the predecessor, leases, replay and disposal. Codec paths validate ordering and bounds. Process and fixture cases preserve explicit failure and recovery assertions. |
| 2 method lengths | Direct retirement and certificate-bound partition disposal include test-only interruption and replacement checks. Keep the protected sequence and fault boundaries together. |

The scoped [quality decision](qualification-approval.md) applies only to the unchanged production snapshot. The raw archive contains the initial failed trials, diagnostic and helper invocations, workspace and review logs. Use `gzip -dc qualification-data.json.gz` to read the JSON. Native hosted checks on the main promotion PR remain required. No changes to dev, release, deployment or live state.

## Promotion CI corrections

[Run 52691619750](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/52691619750) failed before audit because the retired producer had removed time from the lockfile. The inverse dependency lookup reproduced exit 101. The new xtask regression failed against the old conditional exception. Unconditional cargo audit passed with four allowed warnings after fetching the database. All 206 xtask tests, strict workspace Clippy on Rust 1.98.1, formatting and workflow policy passed.

[Clippy job 163069563757](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/52691619750/job/163069563757) also reported needless_bool on Rust 1.100. At 0edc4fcc2f81680d6d80400f67bf0aa9124acc69 the worker domain check now returns the positive conjunction. Same scope, same artifact root and successful validation are required in that order. An absent record still returns false and validation errors still propagate. This is the only production diff against the measured snapshot. Four worker recovery tests and 28 refresh recovery process tests passed, with one ignored subprocess fixture. Local strict Clippy, fmt, workflow and source gates passed. An intermediate release gate correctly rejected staged changes before commit and passed on the committed tree. Full hosted CI must confirm the replacement revision.

The aggregate AST Metrics rerun against cbf92991364f710e8d06c2a94a0ec857ebf15e9e passed its configured gate. The archived 624 entries plus the following delta account for all 625 findings. The existing aggregate complexity finding for src/storage/maintenance/lifecycle/controls/workspace/registration/recover/worker.rs fell from 40 to 39. The sole addition was a high maintainability-regression finding for crates/xtask/src/workflows/tests/mod.rs, index 69 to 61. Retain the test because it detects orphaned dependency checks and advisory exceptions. No other finding changed. The supplemental decision covers this exact delta.

[Run 52692691825](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/52692691825) passed hosted advisory and Rust 1.100 Clippy checks. All four Windows integration shards failed to reach debug phase barriers. Shard 2 explicitly reported unexpected lifecycle fixture before the marker. A local equivalent-path regression failed with one canonical and one unresolved executable path. At 4f84c11d99cbc09b3ae823a3234721027f2bbabd the debug worker canonicalizes its executable before deriving the literal sibling deps path. It still rejects another parent or name, including a fixture redirected outside the worker directory. The test executable remains canonicalized. No release behavior, timeout or containment change.

Local reruns passed 19 worker tests, 28 recovery tests and 12 maintenance tests. One subprocess helper was ignored as a standalone test. Strict workspace Clippy, formatting, workflow checks and release gate passed. The aggregate AST Metrics gate passed with 623 findings. Apply the prior 625-entry accounting and these changes solely to src/materialization_worker/execute.rs. The phase_fixture complexity warning and estimated bugs regression disappeared. File complexity moved from 22 to 26 and maintainability from 54 to 49 with debug validation and regression coverage.

## Native fixture capture

[Run 52695308714](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/52695308714) still failed macOS integration and all four Windows integration shards. The native runner copies the CLI to a temporary directory. Cargo executes the test from a separate build directory. On Linux, copying the CLI to a fresh temporary directory and setting CARGO_BIN_EXE_codebase-graph to that copy when launching the storage_maintenance test executable reproduced the same unexpected lifecycle fixture at line 165. Path normalization alone was insufficient.

At f7f1ee024c403880038098fde1554b0f6926761a the three barrier launch sites use tests/support/phase_fixture.rs. Coordinator review checked the unchanged ordinary sibling path, canonical parent comparison, exclusive copy, executable permissions, test-thread lifetime, owned file removal and untouched worker guard. No additional reviewer was used. An intermediate edit failed compilation due to a missing delimiter and was corrected before testing. The initial helper added a complexity warning. Splitting copying from validation removed it. AST Metrics against cbf92991364f710e8d06c2a94a0ec857ebf15e9e passed with the identical 623 findings. Formatting, strict workspace Clippy, workflow and source gates passed.

On Linux run cargo test --offline --locked --test refresh_recovery_process --test storage_maintenance with test debug information disabled. Repeat with the same two compiled harnesses, RUST_TEST_THREADS=1 and CARGO_BIN_EXE_codebase-graph set to the separate copy above. Both layouts passed 29 refresh and 13 maintenance tests each, including redirected directory refusal and cleanup. Each kept one ignored standalone subprocess helper. Captured deps was empty afterwards. Hosted promotion must independently pass on Windows and macOS. No benchmark or release behavior changed.

## Native test roots and historical catalog

[Run 52698364971](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/52698364971) passed all four Windows integration shards. macOS unit failed ten cases and the integration job was cancelled. Windows unit shards 3 and 4 failed historical association, recovery, collector and retirement cases.

On Linux set TMPDIR to a symlink to an existing scratch directory when launching the library harness. All ten macOS failures reproduced, as did the new physical-parent regression. On 57a9824c8b32678f0abcc7216f10ab1ee11a44ac all eleven passed. The storage_foundation harness passed 311 under the alias. Ordinary cargo test --offline --locked --lib --test storage_foundation passed 1,084 plus 311. Two external producer oracles and one subprocess-only helper retained their existing ignores. Coordinator review confirmed only the existing Unix parent is resolved, leaving new leaves uncreated.

With literal backslashes in a Linux TMPDIR, both positive association tests and interrupted Direct retirement failed. Question mark, colon and plain directory controls passed the association check. The new escaped catalog regression failed with invalid escape at column 23. At b46689d2522f601ae1a91374301b9238907bad20 it passed. The test-only catalog builder checks the frozen page and all seven matching length descriptors before updating the embedded JSON. Four raw path columns retain fixed width. The explicit Direct recovery test canonicalizes the created repository. Unit diagnostics expose retirement errors while preserving pending cleanup. No eligibility checks or test assertions changed.

The library harness under a temporary path containing Windows-style backslashes passed 28 tests selected by legacy::association::, syntax_retirement::, direct_recovery_restores_real_graph_and_search_after_sidecar_rename and catalog_escapes_the_root_inside_json_only. Six more passed with filters dc_s5_former_default_direct, dc_s5_real_referenced_ and dc_s5_existing_old_current. This does not establish native Windows behavior. Full native CI remains mandatory.

Strict workspace Clippy, formatting, workflow policy, release gate and configured AST Metrics passed. Compared with the previous 623 findings, historical.rs complexity moved from 17 to 21 and added a 91 logical lines finding. The retirement file moved from 31 to 34, its entry function from 14 to 15 and added a 33 lines finding. The unchanged maintainability score of 63 moved to line 72. Total 625 findings. Sole coordinator review covered the integrated changes, error handling and preservation of production checks.

## Exclusive retirement lock

[Run 52704105368](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/52704105368) passed Windows integration, association and historical collector cases. Windows unit shards 3 and 4 still failed seven retirement cases. Test diagnostics reported legacy reference domain busy. The second epoch observation tried to read the incarnation via a separate handle while holding the root's exclusive lock. Windows denies this read. The ordinary observer still reads the path. Retirement now passes the held lock through the existing incarnation validator, which checks the handle identity and current path. Activity, cohort, scope, coverage and expected epoch checks remain required. Errors and contention still defer.

Before the fix the private begin helper accepted a root different from the expected domain in the regression test. At 667ba4076064bb094631f7044e44116110b76e5c it rejected that mismatch without changing either epoch, accepted the correct lock and rejected the stale epoch on retry. On Linux cargo test --offline --locked --lib -- ownership:: syntax_retirement:: legacy::association:: direct_recovery_restores_real_graph_and_search_after_sidecar_rename passed 113 tests. An initial invocation missing the argument separator failed before running tests. The syntax_migration integration suite passed 10 tests. Strict workspace Clippy, formatting, workflow policy, release and configured AST Metrics passed. Compared with the previous 625 findings, existing.rs now has a complexity finding at 12 in place of its coupling finding and retains the 62 to 55 maintainability finding. reference_epoch.rs adds a coupling finding at 11. Total 626. Coordinator alone reviewed the diff and test evidence.

Two fresh concurrent scratch runs used qualify.fixture with eligible inputs, qualify.run for full seed and changed migration, and the debug CLI with SHA-256 f7737a55b4e372ea93d7b2d95a229bc429e042f08e12596f03181e77c63358e6. Both 4.2.1 and 5.2.0 went from 48,644,096 to 4,235,264 allocated bytes. Additional observed peaks were 102,400 and 98,304 bytes respectively. Migration took 139.276 and 137.502 seconds respectively. Both published syntax-v6 and retired the old database and manifest. Cleanup remained pending as previously documented. These checks supplement the matched trials. Windows still requires a green hosted run.

## Managed test writer identity

[Run 52707142367](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/52707142367) passed Windows Direct retirement, the new epoch regression and managed commit after a held reader. Only two Windows unit cases still failed, managed_build_only_verified_prior_counts_as_control and managed_build_retires_after_supervisor_releases_domain. Both use the same managed_build fixture. The producer recorded the writer address before the fixture resolved its repository path.

The new alternate spelling test failed on Linux with child/../repo in the producer path and repo in the captured storage identity. At c0c5d60be8a284509eea34083a45b1be15ef596b the fixture resolves the created directory once before generating the configuration, database and options. All 14 syntax_retirement:: tests passed, including the two Windows cases, the alternate spelling and the external configuration refusal. The coordinator verified this diff changes test setup and adds a regression without altering production or existing checks. No independent reviewer. Formatting, strict Clippy, workflow policy, source and configured AST Metrics gates passed. Of the 626 findings only the test file values changed, with complexity 52 to 54, logical lines 313 to 323 and total lines 551 to 571. Production measurements remain applicable. Full native verification must pass before main.

## Read-only receipt verification

[Run 52710184741](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/52710184741) passed all 25 CI jobs including both native artifacts. CodeQL and the remaining checks passed too. The Linux workspace on the same staging tree passed 1,872 tests across 34 harnesses with four existing ignores, two separately generated oracles and two subprocess helpers. The open [review finding](https://github.com/rabii-chaarani/codebaseGraph/pull/824#discussion_r5094901733) identified additional Windows rights requested during a read.

On Linux, a temporary assertion at the directory opener recorded write requests for a restricted syntax-v6 root. The restricted-store test failed on this assertion before the correction and passed after changing only the opener used by check_receipt. The Unix opener normally ignores the write flag. The assertion was removed before commit. The permanent test restricts the scratch directory, invokes search and health, restores permissions, and checks the exact source path and generation. On Windows it denies create and write-attribute access and requires a failed directory creation probe. No repository or live store permissions change.

At 6f4a6e0529a5bcc0b70425e76df2acdfe24542dd the syntax_api and syntax_migration integration suites passed 12 cases including substituted-store refusal and the new read-only regression. The api::syntax::, storage::syntax:: and api::materialization::migration:: library filters passed 27 tests. Strict workspace Clippy, formatting, workflow policy, release gate and AST Metrics passed. All 626 findings match the prior snapshot. Coordinator review confirmed identity comparisons, receipt bytes, missing-store handling, publication and writer permissions are unchanged. Full CI must confirm Windows ACL behavior before resolving the thread and promoting.

## Restricted directory test enforcement

[Run 52714675682](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/52714675682/job/163145288642) failed the Windows directory write probe. The icacls process had exited successfully but the test could still create a child. This invalidated the test setup. The assertion remains mandatory.

At ee249a593a1dbd19a70623a1302c564aba74cf07 the Windows test builds the native path component by component. Windows PowerShell saves the scratch directory access descriptor, applies a current-user deny for write rights without inheritance, and signals readiness. The test checks both directory creation and the former write-capable anchor request. Closing the guard's stdin triggers restoration and descriptor comparison in a finally block. The test requires successful restoration before checking the probes and read results. There is no change to production access or to the matched measurements.

Sole coordinator review checked the scope of permissions, guard lifetime and failure paths. Linux passed 12 syntax_api and syntax_migration integration tests, strict workspace Clippy, formatting, workflow policy, source gate and configured metrics, with 626 identical findings. Linux cannot validate Windows ACL semantics. Native hosted verification remains required before resolving the review and promoting.

## Scratch directory descriptor restoration

[Windows integration 3](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/52716777582/job/163152815210) failed exact restoration after the directory API applied the saved rules. Because the restoration assertion preceded inspection of the probes and read results, this run does not establish restricted access. The concurrent Linux workspace run on the production source passed 1,873 tests across 34 harnesses. Two external producer fixtures and two subprocess helpers retained their existing ignores.

At 25639bea47ec6b758e828d3b7f9d432a7b9adf35 the Windows test saves the binary descriptor before changing any rules. It sets only the scratch directory's discretionary ACL through SetFileSecurityW, uses the original binary descriptor in finally and requires case-sensitive equality of the restored access descriptor string. The coordinator verified the use of the same directory, retained probes, search and health assertions and absence of any production change. Linux reran 12 syntax API and migration tests, strict workspace Clippy, formatting, workflow policy, release and AST Metrics successfully. The 626 findings are unchanged. Only Windows hosted execution can verify the ACL behavior.

## Effective rights throughout both reads

[Run 52719699532](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/52719699532/job/163162711289) passed the exact restoration assertion. Opening the former write-capable handle in the runner temporary directory succeeded, invalidating the access precondition. No conclusion about denial can be drawn from a successful ACL setter alone.

At a53373d6bb3c3d66859888d84468e48c344a2902 only the Windows read-only case selects LOCALAPPDATA/Temp for its new fixture. Other fixtures retain the standard temporary parent. The guard limits the test identity to read and execute on the directory and checks an explicit deny before signaling readiness. Rust sends the release byte after the directory probe, handle probe, search and health processes. The guard checks the rule again before restoring the saved descriptor. EOF or a failed check also triggers restoration. The original checks for both denied operations, exact ACL restoration and successful reads remain mandatory.

Sole coordinator review covered the fixture scope and handoff. The 12 Linux syntax_api and syntax_migration tests passed, as did formatting, strict Clippy, workflow policy, release and AST Metrics. All 626 findings match the previous report. No production or benchmark changes. Only a green Windows run establishes the new permission checks.

## Unprivileged reader

[Windows integration 3](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/52722126036/job/163170587872) passed guard readiness, write-denial rule checks, release and exact restoration but the administrative runner still opened the handle with backup semantics. The test remained red.

At 36e099636c230734222fd41e7d2b47a3ffd5c494 the Windows test launches only itself with an exact single-test selection. The dedicated reader process disables its own privileges and verifies the enabled privilege count is zero before the probes. The enclosing harness requires successful child exit and an explicit marker emitted after both reads and all probes pass. The ACL guard is started before privilege reduction and still restores the descriptor on input closure. No changes to the parent, production or other tests. Coordinator review checked isolation, handle lifetime and the retained assertions. Linux passed 12 syntax API and migration tests, strict workspace Clippy, formatting, workflow policy, source gate and AST Metrics with 626 identical findings. Full Windows hosted verification remains required.

## Ordinary Windows traversal

On 8bf9ebcb3975121c7edfb84b8eb200accfbef433 [Windows integration 3](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/52725194617/job/163180734936) passed the zero-privilege check, both denial probes and restoration. Search then reported access denied while resolving the repository root.

At 52f81159111b465eea34057d6406e346ec3f7853 the reader can retain only its existing SeChangeNotifyPrivilege during CLI reads. The parent cleans the scratch directory after child exit. Coordinator review checked that nothing grants privileges, both write probes precede the CLI calls, a second check requires zero enabled privileges and both denials again, and the ACL guard, success marker and result assertions remain in place. No production or workflow changes. Linux passed all 12 syntax_api and syntax_migration tests, strict workspace Clippy, formatting, workflow policy and release source gate. AST Metrics against cbf92991364f710e8d06c2a94a0ec857ebf15e9e returned the same 626 findings. Native Windows behavior remains subject to the full promotion checks on [#824](https://github.com/rabii-chaarani/codebaseGraph/pull/824).
