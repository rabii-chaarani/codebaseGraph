# COD-166 evidence ledger

Status: pre-implementation. Exact baseline: `main` `39ecad3eea8b028c2578aea58c63df0eb49b6b33`, release 5.2.0.

The [hosted COD-165 audit job](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/51752574351/job/159988647775) failed on the unchanged main `Cargo.lock`: `ammonia` 4.1.9, RUSTSEC-2026-0716, remediation `>=4.1.11,<4.2.0` or `>=4.2.7`. The older [main CI run 50711223949](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/50711223949) passed on 2026-12-21, before the advisory was published. Its audit pass is historical, not current qualification.

The exact-main local workspace baseline was executed before COD-166 edits in `/workspace/main-dev-alignment`: `CARGO_TARGET_DIR=/workspace/codebaseGraph/target CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 RUST_TEST_THREADS=1 cargo test --workspace --locked`. The root lib target reported 1,047 passed, 110 failed, 2 ignored and stopped the workspace command; all 110 failure bodies traced to the unavailable Linux LadybugDB JSON extension download through this environment's proxy. Log `/tmp/cod165-main-baseline-retry.log`, SHA256 `b9097a60442fabed73ef767efd9db9c911b9a5adf56ec6fed92ce51af6e789ba`. A separate first attempt exhausted shared disk, recorded in [COD-165 evidence](https://github.com/rabii-chaarani/codebaseGraph/blob/3be0033f7aebfadae98b089c941b591007651148/docs/specs/COD-165/evidence.md) on its docs branch. No product, test or lockfile edit preceded these runs.

Local `cargo audit --ignore RUSTSEC-2026-0009` could not run because the `cargo-audit` subcommand is not installed here (`/tmp/cod166-audit-red.log`). The hosted audit failure above is the reproducible red gate. Green audit and full applicable CI, final SHA, independent reviews and merge evidence remain pending.
