# Running the qualification probes

The Rust sources here are maintained versions of standalone diagnostic programs. Results in the historical evidence directories describe the original programs only. The original source bytes are preserved beside each result with an additional `.txt` suffix. Historical inventories retain the names used during qualification.

To reproduce the original directory layout for an inventory check, use a separate checkout of [the pre-refactor revision](https://github.com/rabii-chaarani/codebaseGraph/tree/147b415316d909358aa32679c623fbe6e0813c31). For a single file, compare the SHA-256 digest of the archived text with the digest listed under its original name.

## Delayed acknowledgment

Run `rustc --edition 2021 docs/probes/ack/main.rs -o /tmp/delayed-ack` and then `/tmp/delayed-ack` with loopback available. Both connections should authenticate and commit once. A 350 ms delay should exhaust the short budget and fit the long one.

The [original source](../specs/CBG-PLAT-01/execution/pr163-start-ack/diagnosis/authenticated_delayed_ack.rs.txt) belongs to the PR 163 diagnosis.

## Windows native extensions

Use `windows/main.rs` as the binary target of an edition 2021 Cargo consumer with dependencies on this checkout of `codebase-graph` and `lbug = "0.19.0"`. In the [qualification environment](../specs/CBG-PLAT-01/execution/cod53-windows-qualification.md), run `create <root>` followed by `reopen <root>` in a fresh process. Run `download-negative <separate-root>` only with the empty cache and blocked proxy configured for that control.

The [original source](../specs/CBG-PLAT-01/execution/cod53-windows-qualification-evidence/native-probe.rs.txt) has SHA-256 `66015b12a528c8608f73c7afaf46c7ac1d52f724febe6415881b7e3623ccc604`.

## Tilde path rejection

On Unix use `tilde/main.rs` as an edition 2021 Cargo binary with a path dependency on this checkout of `codebase-graph`. Set `PROBE_ROOT` to a fresh absolute temporary directory. The wrapper must reject the transformed address before creating a literal tilde directory. The current wrapper has fixed the locking defect shown by the historical reproducer.

The [original source](../testing/graph-disk-cleanup-v2-evidence/s2-wrapper-tilde-probe.rs.txt) has SHA-256 `b24770c4ca6526c0d200eec787da638442dc8eedb3936cca1f4330ee51686cc5`.
