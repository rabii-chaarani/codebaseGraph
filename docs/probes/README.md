# Running the qualification probes

The Rust sources here are maintained versions of standalone diagnostic programs. Results in the historical evidence directories describe the original programs only. The original source bytes are preserved beside each result with an additional `.txt` suffix. Historical inventories retain the names used during qualification.

To reproduce the original directory layout for an inventory check, use a separate checkout of [the pre-refactor revision](https://github.com/rabii-chaarani/codebaseGraph/tree/147b415316d909358aa32679c623fbe6e0813c31). For a single file, compare the SHA-256 digest of the archived text with the digest listed under its original name.

## Delayed acknowledgment

Run `rustc --edition 2021 docs/probes/ack/main.rs -o /tmp/delayed-ack` and then `/tmp/delayed-ack` with loopback available. Both connections should authenticate and commit once. A 350 ms delay should exhaust the short budget and fit the long one.

The [original source](../specs/CBG-PLAT-01/execution/pr163-start-ack/diagnosis/authenticated_delayed_ack.rs.txt) belongs to the PR 163 diagnosis.

## Historical database probes

The Windows and tilde probes below exercise retired interfaces. Use a
separate [pre-retirement checkout](https://github.com/rabii-chaarani/codebaseGraph/tree/7ec50e9ceaa01b56ffe9140a088f9688de632584)
for both the source and dependencies. They cannot run against v6.

### Windows native extensions

Use `windows/main.rs` as the binary target of an edition 2021 Cargo consumer with dependencies on the pre-retirement checkout of `codebase-graph` and `lbug = "0.19.0"`. In the [qualification environment](../specs/CBG-PLAT-01/execution/cod53-windows-qualification.md), run `create <root>` followed by `reopen <root>` in a fresh process. Run `download-negative <separate-root>` only with the empty cache and blocked proxy configured for that control.

The [original source](../specs/CBG-PLAT-01/execution/cod53-windows-qualification-evidence/native-probe.rs.txt) has SHA-256 `66015b12a528c8608f73c7afaf46c7ac1d52f724febe6415881b7e3623ccc604`.

### Tilde path rejection

On Unix use `tilde/main.rs` as an edition 2021 Cargo binary with a path dependency on the pre-retirement checkout of `codebase-graph`. Set `PROBE_ROOT` to a fresh absolute temporary directory. The wrapper must reject the transformed address before creating a literal tilde directory. The current wrapper has fixed the locking defect shown by the historical reproducer.

The [original source](../testing/graph-disk-cleanup-v2-evidence/s2-wrapper-tilde-probe.rs.txt) has SHA-256 `b24770c4ca6526c0d200eec787da638442dc8eedb3936cca1f4330ee51686cc5`.

## Maintenance accounting, JSON and cursor checks

The [original source](../testing/graph-disk-cleanup-v2-evidence/s3-facts-probe.rs.txt) has SHA-256 `a0bcf2101afc8f0d860123aceea0ce98e5d6987eab2e88f175c45e35eee799fe`. The maintained probe uses the checkout's private storage modules. It counts byte corruptions using the current cursor format. Build with the test accounting methods enabled and run as a standalone process so the allocator fault injection is isolated.

From the repository root on Unix with a default Cargo target directory, run

```sh
cargo build --locked --lib
deps=target/debug/deps
rustc --edition 2021 --cfg test docs/probes/facts/main.rs \
  -L dependency="$deps" \
  --extern sha2="$(ls -t "$deps"/libsha2-*.rlib | head -1)" \
  --extern serde_json="$(ls -t "$deps"/libserde_json-*.rlib | head -1)" \
  -o target/maintenance-facts
target/maintenance-facts
```
