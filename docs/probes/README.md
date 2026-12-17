# Running the qualification probes

The Rust sources here are maintained versions of standalone diagnostic programs. Results in the historical evidence directories describe the original programs only. The original source bytes are preserved beside each result with an additional `.txt` suffix. Historical inventories retain the names used during qualification.

To reproduce the original directory layout for an inventory check, use a separate checkout of [the pre-refactor revision](https://github.com/rabii-chaarani/codebaseGraph/tree/147b415316d909358aa32679c623fbe6e0813c31). For a single file, compare the SHA-256 digest of the archived text with the digest listed under its original name.

## Delayed acknowledgment

Run `rustc --edition 2021 docs/probes/ack/main.rs -o /tmp/delayed-ack` and then `/tmp/delayed-ack` with loopback available. Both connections should authenticate and commit once. A 350 ms delay should exhaust the short budget and fit the long one.

The [original source](../specs/CBG-PLAT-01/execution/pr163-start-ack/diagnosis/authenticated_delayed_ack.rs.txt) belongs to the PR 163 diagnosis.
