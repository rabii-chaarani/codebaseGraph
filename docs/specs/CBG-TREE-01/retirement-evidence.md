# COD-161 · R9 / A9 retirement evidence

[Linear](https://linear.app/codebasegraph/issue/COD-161) ·
[approved scope](https://github.com/rabii-chaarani/codebaseGraph/blob/659f1f90efcfcb5e83878610c154ee9f61d6ba57/docs/specs/CBG-TREE-01/retirement.md) ·
[decision and handoffs](retirement-approval.md) ·
[case inventory](retired-cases.md) · [boundary coverage](retirement-coverage.md) ·
[metrics review](retirement-metrics.md).

Base staging 7ec50e9ceaa01b56ffe9140a088f9688de632584.
[Implementation](https://github.com/rabii-chaarani/codebaseGraph/commit/6151301c53f6c76ca696a69e49f3435f74faca94)
6151301c53f6c76ca696a69e49f3435f74faca94, tree 3e72e520edfefa982b53a4897e0dab345b89f2e3.
The delivery commit adds evidence only. Maintainer retains closure.

## Acceptance

| Outcome | Implementation | Executed checks |
| --- | --- | --- |
| Syntax-only runtime and packages | Cargo.toml, Cargo.lock, build.rs, src/parser, src/scan/syntax.rs, crates/xtask, crates/k-wiki | tests/retirement.rs, crate archive and lock inspection, packaged size check, both artifact smokes, policy checks |
| Single public contract | src/api/syntax, src/api/graph_read, src/adapters, src/agent_hooks | tests/syntax_api.rs, tests/agent_hooks_process.rs, CLI and stdio checks. Seven tools. Reject retired input and pre-upgrade cached advisories. |
| Verified publication before disposal | src/api/materialization/migration, src/storage/syntax/checked.rs, src/storage/maintenance/lifecycle/{syntax_retirement,generations/syntax_retirement}.rs | tests/syntax_migration.rs, tests/generation_storage.rs, storage syntax_retirement tests. Retain foreign files and leased data. Reopen D08 receipts without rewriting. |
| Safe supervision and recovery | src/materialization_worker, src/storage/maintenance/{collection/candidate/worker,lifecycle/workspace_gate/pending}.rs | tests/refresh_recovery_process.rs, tests/watch_storage.rs, tests/storage_maintenance.rs and worker_recovery tests. Keep evidence until authenticated terminalization. |

## Failure history and corrections

- The unchanged D08 library had 1,251 passes, 103 failures and two ignored cases. The first retirement regression run exposed three remaining producer or fallback surfaces. Intermediate builds also exposed retired imports, stale install previews, fixture assumptions, missing captures in receipt encoding, unused items, lint failures and coverage gaps.
- The first assembled library passed 1,027 and failed 35, including 25 collector cases. Two generation and one watch scenario also failed. The final mappings retain the original controls, including the six earlier process failures, historical wire fixtures and real leases. Reopening the old managed store and proving a partial staging capsule fixed the two long collector failures. All 26 collector scenarios passed in the first integrated library run.
- The first workspace pass reported 1,846 passes and one failed assertion across completed harnesses. An empty untracked db_writer directory left after removal failed the absence check. Removing the empty directory fixed it without changing the assertion. A concurrent rebuild also replaced the library needed for the wiki doctest. The rerun used an isolated build directory for subsequent edits.
- Independent review reproduced a worker holding its own cleanup lock, a managed external config lacking repository binding, a late Direct publication risk, retained controls counted as unknown, and a lost worker descriptor under contention. Worker completion now binds the exact admitted predecessor and durable successor. Lock contention on authenticated Building registrations preserves the descriptor. Sealed work remains eligible for ordinary maintenance.
- A stress run initially accumulated 40 worker directories in 80 builds. Replaying at most one already authorized removal intent under bounded grants fixed the backlog. The run on 05042cd left zero worker roots after each build, one generation throughout and pending work only on builds 1–7 while earlier producer cleanup finished. An independent ten-build run also converged on build eight.
- The diagnostic test initially mislabeled a stationary foreign prior as a changed destination. The final hook review found that an unmarked 5.x advisory could survive an upgrade. Both eligible pre-tool and post-tool fixtures delivered old advice before the fix. The new marker preserves atomic claim, single delivery and busy-lock behavior.

- Two later stress runs exposed an intermittent pending flag even with a stable generation and no residual workers. One-shot startup already schedules a pass. Submitting a second request could leave it queued at shutdown. The final code retains the watcher trigger and the original wait, join and projection. The final 80-build CLI run had zero remaining worker roots throughout and one generation. Pending cleared at build eight and stayed clear. Both symlink and directory diagnostics identify an unverified prior on repeated edits.

## Review and checks

The independent adversarial review covered the integrated diff and corrections through 05042cd. The fresh final reviewer checked the implementation through 0caac9a and confirmed the hook fix. Independent verification used the 05042cd debug executable, including 27 CLI calls, seven tools, three successful MCP calls and five rejections. The review and verification settings were gpt-6.3-astra/high under the maintainer override. The maintainer then assigned all further work to the coordinator, reserving Engineering Decisions for approvals only. The coordinator reviewed the final cache-field expression and one-shot controller correction, reran the affected checks and confirmed no other production changes after those reviews.

The complete workspace rerun used 05042cd3d7c077defde66fb3c6dbfa4b0b5d8d7f.
It passed 1,858 checks across 34 harnesses with four ignored and zero failures.
The only subsequent production edits were the prior diagnostic,
versioned hook cache and removal of the extra one-shot request.
On 6151301c53f6c76ca696a69e49f3435f74faca94, 60 focused library tests
and 73 tests across eight integration binaries passed. One process fixture
remained ignored for direct invocation. These counts overlap the workspace
run. Both hook regressions now pass, including valid once-only delivery.
The CLI stress check used the fixture left by
`managed_build_rejects_changed_successor_and_late_direct_data` with a changed
successor and no Direct pair, under a fresh TMPDIR. It ran
`codebase-graph build --repo-root "$repo" --json` 80 times and checked the
generation, active legacy payloads, cleanup status and worker directory count.
Strict Clippy, formatting, diff, policy, workflow, artifact and package checks
passed. The crate contained 4,951 entries and used 1,848,792 compressed bytes.

## Reproduction

Linux x86_64, Rust 1.98.1. Use a separate target directory for any concurrent
build. The workspace config runs each test binary serially. No live store
or external publication is required.

```sh
export CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2 CARGO_PROFILE_TEST_DEBUG=0
cargo test --offline --locked --workspace --no-fail-fast
cargo test --offline --locked --workspace --lib -- syntax_retirement::tests worker_recovery_ agent_hooks:: adapters::cli::tests::install:: clearing_execution_reports_no_pid
cargo test --offline --locked --workspace --test agent_hooks_process --test syntax_migration --test syntax_api --test generation_storage --test refresh_recovery_process --test retirement --test watch_storage --test storage_maintenance
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings -D unused -D unreachable-code
cargo audit --no-fetch
cargo package --offline --locked --no-verify
cargo package --offline -p k-wiki --locked --no-verify --config 'patch.crates-io.codebase-graph.path="."'
git diff --check 7ec50e9ceaa01b56ffe9140a088f9688de632584
ast-metrics review --base 7ec50e9ceaa01b56ffe9140a088f9688de632584 --report-json /tmp/retirement.json
jscpd src crates tests --format rust --baseline-from-ref 7ec50e9ceaa01b56ffe9140a088f9688de632584 --fail-on-new-clones=0 --new-only --min-lines 5 --min-tokens 50
```

The workspace xtask commands were check-workflows, release-gate with the
tested source SHA, verify-crate-size on the main archive, smoke-artifact
on codebase-graph and smoke-wiki-artifact on k-wiki. Both packages were
created locally with verification disabled for archive inspection.
No package was published.

## Qualification boundaries

The advisory database was local. Audit returned success with four allowed
warnings for basic-toml, rustix, tokio and the yanked pin-project-lite.
AST Metrics remains non-green. Engineering Decisions approved the
[documented exception](retirement-metrics.md) for staging only.
No method length regression or new clone was reported on changed paths.

An independent Linux debug comparison at 05042cd used five alternating trials
on 48 Rust files plus two documents under concurrent load. D08 versus D09
median times in milliseconds were 422 vs 981 cold, 118 vs 745 unchanged,
198 vs 855 after an edit, 91 vs 69 for search and 37 vs 26 for query.
Cold allocated bytes were 307,200 vs 311,296. The extra empty Direct worker
directory used one allocation unit. This flags slower builds and does not
qualify the D10 control or performance thresholds.

The two external native-producer oracle tests need separately generated
synthetic fixtures. Two ignored process fixtures are helpers invoked by
their parent tests. Windows and macOS qualification, cancellation under an
exclusive startup gate, compound faults and the main CI gate remain distinct.
No release, live-store migration or dev update is authorized here.
