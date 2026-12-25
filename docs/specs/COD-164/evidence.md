# COD-164 diagnostic evidence ledger

Status: pre-implementation; observations below are historical controls, not acceptance of a diagnostic implementation.

| Subject | Observation |
| --- | --- |
| `dev` base | `b4cc893f8c65b9c0a5ec7f5e3b7bb8f2c4793d4f`, tree `163e161c85726b47ac71e07bed941edf1cd2f701`. |
| COD-154 control | CI [51513940311](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/51513940311), source `9e50dd4e53d5516aeaaefc8e552a1890e2750d88`, same tree as `dev`; hosted Windows integration shard 1 original and isolated rerun job `159952183374` passed. The rerun's aggregate `required` job failed because only one historical matrix job was rerun; it does not change the shard 1 pass. |
| COD-155 candidate | PR [#808](https://github.com/rabii-chaarani/codebaseGraph/pull/808) head `a160295bd55d0fe31eef2a0a03231bfcef864789`, tree `5dbba9428adc7cb0f342cd4227798f27fdc25fd6`. CI [51729410274](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/51729410274) passed non-native and macOS checks, but Windows integration shards 1, 3 and 4 failed in unchanged `refresh_recovery_process` `graph_health` assertions with post-send 10054. Shard 2 passed. Required gate failed. |
| Isolated candidate rerun | Job `159942538966` reran Windows integration shard 1 alone and failed a different lifecycle case at the same `graph_health` assertion. The bounded trace recorded local response write, then `client_read_zero`/`client_read_failed`, with event loss 1, correlation loss 200 and uncertain correlation; server trace may be incomplete. It does not identify the closing actor or prove peer delivery. |
| Earlier owner evidence | [CBG-RESTORE-01 Windows observations](../CBG-RESTORE-01/windows-response-observation-evidence.md) record pre-COD-155 10054 resets after local response write and no established cause. Existing correlation and receive-progress contracts remain applicable. |

COD-155 changes no `src/coordinator.rs`, daemon, recovery test or lifecycle fixture source. The local CodebaseGraph database for the paused PR worktree was readable but reported zero nodes and no manifest; source inspection located `src/coordinator.rs` and `tests/refresh_recovery_process.rs`. No graph rebuild or model change is claimed. Wiki/Scryer links and original approvals remain in CBG-RESTORE-01; this issue makes no new architecture claim.

## Pinned decision and pre-change test baseline

Engineering_decisions approved revision 0.1 at full SHA `4daa5394ce81f6ca91592fb184bd2e96a99660ac`; the separate [approval record](approval.md) is commit `99d7177` on the same remote branch. Scope is diagnostic only. No source files had been edited when the following baseline commands ran.

Environment: Linux x86-64, Rust `1.98.1 (48a229cea 2026-09-01)`, worktree at `dev` source `b4cc893` plus COD-164 documentation, `CARGO_TARGET_DIR=/workspace/tree6-parser/target` to reuse the single existing 8.4 GB build cache with 5.8 GB initially free, `CARGO_INCREMENTAL=0`. This cache reuse changes build outputs, not the paused COD-155 source or its archived evidence.

| Command / condition | Result and retained evidence |
| --- | --- |
| `cargo test --workspace --locked` with the target environment above | 436 passed, 65 failed in root lib tests because LadybugDB attempted to download `json` through the unavailable proxy. Log `/tmp/cod164-baseline-test.log`, SHA256 `10041c3cc10099d15b8dcce341312b9b93c5aadefc71050d513e958da3c3bf60`. No diagnostic source existed. |
| Same full suite with `RUST_TEST_THREADS=1` | Same 436/65 extension failures; serial test execution did not address the cache path. Log `/tmp/cod164-baseline-serial-test.log`, SHA256 `a065ae1ebbcf21919d49d1d6edc1d960c6b2fcb9cd06c4c449982c7af5be0a3b`. |
| Focused `git_diff_plan_scopes_to_changed_paths` via Cargo | Failed before behavior, while direct execution of the same test binary passed and opened `/home/agent/.lbdb/extension/0.19.0/linux_amd64/json/libjson.lbug_extension`. Cargo's `.cargo/config.toml` forces `HOME=target/test-home` for tests. A local copy of the already installed `json` extension was seeded into that test-home cache; the focused Cargo test then passed. Log `/tmp/cod164-seeded-json-test.log`, SHA256 `6799bce0717d1c0d3a09e0166144ba68cb6a18da3e6c7a4ff05fb9e60cfbdda6`. |
| Full suite with seeded local `json`, `RUST_TEST_THREADS=1` | 500 passed, 1 failed in root lib tests: `api::graph_read::tests::manifest_without_backend_metadata_uses_legacy_ladybug_fts` attempted to download the absent Linux `fts` extension. The extension endpoint returned proxy 403 to `curl`; no Linux FTS binary is packaged in this repository or installed locally. Log `/tmp/cod164-baseline-seeded-json.log`, SHA256 `ebccf076ff0ea314ed17613ade3978d79581d0ae115f865662f037206e5c2b06`. The workspace test command stopped at this failing target, so later target groups were not executed in that invocation. |

The baseline failures are environmental extension availability, not evidence for or against the Windows reset. All existing tests remain unchanged and enabled. Focused coordinator/recovery tests, final full applicable checks and hosted CI must still be recorded after implementation; the Linux FTS local limitation remains open unless its compatible binary becomes available.

Pending: red/green diagnostic tests; final source SHA; final full local checks; independent review; final-head hosted native observations and trace-loss assessment. A clean rerun alone cannot close the cause question or qualify COD-155.
