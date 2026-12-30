# COD-161 · metrics review

Implementation `6151301c53f6c76ca696a69e49f3435f74faca94` against staging `7ec50e9ceaa01b56ffe9140a088f9688de632584`.

The AST Metrics comparison failed. The repository report lists 78 new critical findings, 436 other regressions and 71 improvements. Intersecting report paths with the Git diff gives 137 findings across 66 paths. Of these, 104 concern whole files or modules, 23 flag new functions and 10 flag increases in function complexity. No changed method exceeds the new length thresholds. The clone comparison reports zero new clones over 5,360 Rust files.

Engineering Decisions reviewed the increase from 121 to 137 changed-path findings and accepted these tradeoffs only for COD-161 staging. The extra branches check predecessor identity, authenticated dispatch, exclusive access, bounded replay and revalidation before disposal. The last two corrections added one aggregate for hook claim complexity (11). The migration retirement module now measures 27, and the retirement tests measure 42 with 254 logical lines. The tests distinguish both publication paths, invalid prior types and precise pending messages. The comparison remains open for main qualification. Source checks and guard conditions were retained.

The count includes all findings for that path. Function names identify each cyclomatic finding. Values are the measured complexity after the change. The final column records the responsibility that accounts for the remaining branches or file-level cost.

| Path | Count | Functions | Reason for retaining the checks or structure |
| --- | ---: | --- | --- |
| `build.rs` | 1 | — | Remove native link setup while retaining the build entry point. |
| `crates/k-wiki/src/graph_context/translation.rs` | 1 | — | Translate syntax-only results for the independent wiki client. |
| `crates/xtask/src/graph_smoke/cli.rs` | 3 | `check` 10 | Exercise the supported CLI and reject retired requests on packaged binaries. |
| `crates/xtask/src/macos/audit.rs` | 1 | — | Maintain per-platform dependency auditing after removing extension handling. |
| `crates/xtask/src/native_artifacts/build/staging/package.rs` | 1 | — | Keep staging inventory and archive validation together. |
| `crates/xtask/src/native_capture.rs` | 1 | — | Preserve independent native test diagnostics and capture. |
| `src/adapters/cli/dispatch/syntax.rs` | 1 | — | Translate syntax subcommands and flags into public API requests. |
| `src/agent_hooks/claim.rs` | 1 | — | Validate the exact private syntax cache format before delivering a claimed advisory. |
| `src/api/context/runtime/managed.rs` | 1 | — | Resolve managed ownership separately from the active syntax snapshot. |
| `src/api/core/catalog_tests.rs` | 1 | — | Verify the closed operation registry and invalid inputs. |
| `src/api/core/health.rs` | 1 | — | Expose readiness and maintenance evidence without opening a database. |
| `src/api/core/normalize.rs` | 1 | — | Validate supported argument combinations at one public boundary. |
| `src/api/graph_read/native/tests.rs` | 2 | — | Retain native query and capture parity assertions. |
| `src/api/graph_read/offline/tests.rs` | 2 | — | Retain offline reads and ordering checks. |
| `src/api/graph_read/session/watch.rs` | 1 | — | Keep watch requests on the existing session owner. |
| `src/api/lifecycle/config/persist.rs` | 1 | — | Preserve configuration writes and rollback handling. |
| `src/api/materialization/migration.rs` | 1 | — | Publish immutable syntax input under existing writer authority. |
| `src/api/materialization/migration/authority.rs` | 5 | `observe` 12 | Distinguish active, interrupted, unverified and absent predecessors before cleanup. |
| `src/api/materialization/migration/destination.rs` | 2 | — | Validate the syntax root and its owner receipt. |
| `src/api/materialization/migration/retirement.rs` | 1 | — | Reacquire authority after supervision and retain pending diagnostics on uncertainty. |
| `src/api/materialization/migration/selection.rs` | 1 | — | Compare source selection and revalidate before publication. |
| `src/api/syntax.rs` | 3 | — | Expose only the syntax operation family through the facade. |
| `src/api/syntax/catalog.rs` | 1 | — | Describe the supported operations and validate their arguments. |
| `src/coordinator/owner/worker.rs` | 1 | — | Preserve coordinator execution and cancellation ownership. |
| `src/materialization_worker/execute.rs` | 4 | `phase_fixture` 11 | Gate test-only lifecycle descendants on executable location and inherited containment. |
| `src/materialization_worker/isolated.rs` | 3 | `execute_isolated_worker` 10 | Admit cleanup only for authenticated successful outcomes after workspace release. |
| `src/materialization_worker/outcome.rs` | 1 | — | Distinguish cancellation, empty containment, missing result and durable completion. |
| `src/materialization_worker/owner.rs` | 3 | — | Seal prior to cleanup and preserve contention for retry. |
| `src/materialization_worker/publication.rs` | 1 | — | Reconcile publication identity when worker output is lost. |
| `src/materialization_worker/retire.rs` | 4 | `match_request` 18, `recorded_worker` 12 | Bind v2 launch evidence to request, registry, destination and domain. |
| `src/parser/tree_sitter/pattern/mod.rs` | 2 | — | Keep grammar pattern validation at the parser boundary. |
| `src/process_lifecycle/ready.rs` | 2 | `recorded_startup` 20 | Match recorded startup and execution identity before trusting an old workspace. |
| `src/scan/syntax.rs` | 2 | — | Collect supported syntax files and preserve exclusion diagnostics. |
| `src/scan/syntax/tests.rs` | 1 | — | Check ignored, unsupported and invalid inputs through the scanner. |
| `src/storage/maintenance/collection/candidate/worker.rs` | 2 | — | Use the same receipts and removal gates for completed and recovered workers. |
| `src/storage/maintenance/historical.rs` | 1 | — | Rebind historical test data to isolated fixture paths without reviving production. |
| `src/storage/maintenance/legacy/staging/tests/fixtures.rs` | 2 | `awaiting_first_publication` 13, `observe_accepted_staging_job` 18 | Differentiate incomplete first publication from an established staged job. |
| `src/storage/maintenance/lifecycle/controls/workspace/registration.rs` | 3 | — | Keep worker registration on the lifecycle control owner. |
| `src/storage/maintenance/lifecycle/controls/workspace/registration/recover.rs` | 1 | — | Separate authenticated recovery from general discovery. |
| `src/storage/maintenance/lifecycle/controls/workspace/registration/recover/worker.rs` | 4 | `seal_recovered_worker` 11, `verify_worker` 15 | Check the worker, domain, startup gate, owner and mutation before sealing. |
| `src/storage/maintenance/lifecycle/controls/workspace/registration/update/lock.rs` | 1 | — | Distinguish contention from invalid controls without a second lock probe. |
| `src/storage/maintenance/lifecycle/generations/discovery/scan/managed.rs` | 4 | `discover` 11 | Revalidate binding after observing a missing managed pointer. |
| `src/storage/maintenance/lifecycle/generations/discovery/scan/managed/open.rs` | 2 | — | Count residual entries while recognizing only the exact payload-free prior. |
| `src/storage/maintenance/lifecycle/generations/publication/seal.rs` | 2 | `seal_fixture` 10 | Seal test-only publication evidence through existing ownership rules. |
| `src/storage/maintenance/lifecycle/generations/syntax_retirement.rs` | 9 | `open` 18, `recheck` 12, `controls` 10, `dispose_generation` 16, `verify` 10 | Check named controls, lock identities, leaves and original pointer before each effect. |
| `src/storage/maintenance/lifecycle/ownership/reference_mutation/begin/existing.rs` | 2 | — | Demand an exclusive reference epoch for disposal. |
| `src/storage/maintenance/lifecycle/ownership/registration.rs` | 3 | `single_registration` 12 | Reject extra registrations and ambiguous Direct bindings. |
| `src/storage/maintenance/lifecycle/retirement/pair.rs` | 3 | — | Validate Direct pair state and recover interrupted retirement. |
| `src/storage/maintenance/lifecycle/syntax_retirement.rs` | 3 | `retire_syntax_legacy` 14 | Admit managed and Direct cleanup only for a verified published successor. |
| `src/storage/maintenance/lifecycle/syntax_retirement/association.rs` | 3 | `collect` 11 | Require a bounded matching historical catalog and manifest. |
| `src/storage/maintenance/lifecycle/syntax_retirement/direct.rs` | 6 | `recheck` 11, `verify_database` 10, `retire` 12 | Verify the original pair, association, leases and registration before unlinking. |
| `src/storage/maintenance/lifecycle/syntax_retirement/tests.rs` | 2 | — | Exercise protected readers, foreign markers, late publication, retries and convergence. |
| `src/storage/maintenance/lifecycle/workspace_gate/pending.rs` | 3 | `finish_removal` 10 | Bound replay to one durable removal intent and recheck its entire specification. |
| `src/storage/maintenance/lifecycle/workspace_gate/prepared/access.rs` | 1 | — | Match a worker terminal scope before advancing its removal. |
| `src/storage/managed/recovery/required.rs` | 1 | — | Keep recovery checks ahead of managed publication. |
| `src/storage/managed/write/admission.rs` | 1 | — | Retain the existing managed admission and writer lease. |
| `src/storage/run_workspace/scope/parent.rs` | 1 | — | Pin the original workspace parent identity. |
| `src/storage/syntax/checked.rs` | 4 | `retirement_ready` 10 | Verify receipts, journal absence and durable owner before retirement. |
| `src/storage/syntax/checked_tests.rs` | 2 | — | Check corruption, interrupted commit and exact D08 compatibility. |
| `src/storage/syntax/inventory.rs` | 2 | — | Preserve the encoded profile needed to reopen D08 inventories. |
| `src/storage/syntax/mod.rs` | 2 | — | Keep snapshot reads and writer admission on one store. |
| `src/storage/syntax/tests.rs` | 2 | — | Verify receipt integrity, reuse and clean rebuild behavior. |
| `tests/coordinator_process.rs` | 1 | `twenty_mcp_clients_share_one_coordinator_worker_and_take_over` 33 | Confirm leader takeover and shared execution across twenty clients. |
| `tests/support/storage_maintenance/collector.rs` | 1 | `dc_s5_real_mcp_and_writer_progress_during_preparation_and_changed_epoch_blocks_stale_effect` 22 | Run real reader and writer contention and prove stale work cannot publish. |
| `tests/support/storage_maintenance/operations.rs` | 3 | `project_context` 18, `observe_generation` 16, `functions` 20 | Compare ordered hits, syntax identities, native captures and generation changes. |
| `tests/support/storage_maintenance/process.rs` | 2 | `wait_for_native_phase` 33, `wait_for_revision` 27 | Bound phase readiness and revision observation across actual child processes. |
