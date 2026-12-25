# COD-164 diagnostic evidence ledger

Status: pre-implementation; observations below are historical controls, not acceptance of a diagnostic implementation.

| Subject | Observation |
| --- | --- |
| `dev` base | `b4cc893f8c65b9c0a5ec7f5e3b7bb8f2c4793d4f`, tree `163e161c85726b47ac71e07bed941edf1cd2f701`. |
| COD-154 control | CI [51513940311](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/51513940311), source `9e50dd4e53d5516aeaaefc8e552a1890e2750d88`, same tree as `dev`; hosted Windows integration shard 1 original and isolated rerun job `159952183374` passed. |
| COD-155 candidate | PR [#808](https://github.com/rabii-chaarani/codebaseGraph/pull/808) head `a160295bd55d0fe31eef2a0a03231bfcef864789`, tree `5dbba9428adc7cb0f342cd4227798f27fdc25fd6`. CI [51729410274](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/51729410274) passed non-native and macOS checks, but Windows integration shards 1, 3 and 4 failed in unchanged `refresh_recovery_process` `graph_health` assertions with post-send 10054. Shard 2 passed. Required gate failed. |
| Isolated candidate rerun | Job `159942538966` reran Windows integration shard 1 alone and failed a different lifecycle case at the same `graph_health` assertion. The bounded trace recorded local response write, then `client_read_zero`/`client_read_failed`, with event loss 1, correlation loss 200 and uncertain correlation; server trace may be incomplete. It does not identify the closing actor or prove peer delivery. |
| Earlier owner evidence | [CBG-RESTORE-01 Windows observations](../CBG-RESTORE-01/windows-response-observation-evidence.md) record pre-COD-155 10054 resets after local response write and no established cause. Existing correlation and receive-progress contracts remain applicable. |

COD-155 changes no `src/coordinator.rs`, daemon, recovery test or lifecycle fixture source. The local CodebaseGraph database for the paused PR worktree was readable but reported zero nodes and no manifest; source inspection located `src/coordinator.rs` and `tests/refresh_recovery_process.rs`. No graph rebuild or model change is claimed. Wiki/Scryer links and original approvals remain in CBG-RESTORE-01; this issue makes no new architecture claim.

Pending: baseline suite command and result; exact approved spec SHA; red/green diagnostic tests; final source SHA; full local checks; independent review; final-head hosted native observations and trace-loss assessment. A clean rerun alone cannot close the cause question or qualify COD-155.
