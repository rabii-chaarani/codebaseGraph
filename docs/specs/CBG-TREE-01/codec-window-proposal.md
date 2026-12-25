# COD-155 proposed frame window correction

The final reviewer found that zstd-native 0.1.2 accepts a dictionary-free
compressed match farther back than the Zstandard frame's advertised window.
The codec's frame header and block checks bound allocation and block sizes,
but do not validate each resolved sequence offset. Both its slice and
streaming decoders can retain more history than the announced window.
This is an R3/A3 format validation defect. The reviewer left P2 open.

## Proposed amendment for engineering_decisions

Preserve the approved zstd-native 0.1.2 encoder, compression level, frame
format, physical receipt, 2 MiB maximum window and pinned source provenance.
Vendor the exact licensed zstd-native 0.1.2 source with a narrow decoder
change. Carry the announced frame window to BlockDecoder at frame start.
In the shared sequence execution path, reject each fully resolved offset
above that window before either the fast copy or the exact-size end path.
Cover repeat offsets after history resolution, all CPU dispatch paths and
both public one-shot and streaming entry points. Dictionary-free decoding
is the artifact format. Keep upstream dictionary behavior unchanged.

The new writable scope would be Cargo.toml, Cargo.lock, the vendored crate
under vendor/zstd-native-0.1.2 and this evidence record. Cargo's patch
resolution must make normal workspace builds and packaged downstream builds
use the audited patched source. Check cargo package --list and --allow-dirty,
then unpack the package and compile a downstream consumer. Do not rely on a
workspace-only source patch that packaging drops or on a registry fallback.
Check license and upstream crate checksums as provenance.

Add a red test using a valid compressed frame whose resolved offset exceeds
the announced window with a renewed SHA-256 receipt. Retain a valid match
at the limit. Run the existing 16 codec tests, independent 12,082-case
corpus, system libzstd interoperability, bounds and memory checks, full
workspace suite, formatting, strict Clippy, audit, AST metrics and jscpd.
Compare cold decode costs and peak resident memory against the recorded
four fixtures. Require fresh independent final review on the exact integrated
revision before PR handoff. No storage integration, migration, release or
promotion to main in this amendment.

## Decision status

Proposal only. No vendor code or dependency changes are authorized by this
record until engineering_decisions approves its exact committed revision.

## Scratch feasibility evidence and expanded integration scope

The isolated probe at `/tmp/cod155-vendor-probe` rebased the exact 0.1.2
source into a private module. The upstream archive SHA-256 is
`e0e4ce426b3d029f8360d36e07399180b1249ff017ed8a97ee031207e80df43f`.
Keep its BSD-3-Clause LICENSE. Of 38 Rust source files, 30 need mechanical
`crate::` namespace replacements. The crate root must lose its crate-only
attributes, move from lib.rs to mod.rs, and use the product root's `alloc`.
Seven upstream let chains require edition-2021 desugaring in decoder.rs,
enc/mt.rs, enc/stream.rs, huf.rs and stream.rs. Review those changes
separately for evaluation order, short circuit and temporary lifetimes.
Only block.rs, decoder.rs and stream.rs implement the match-offset guard.
BlockDecoder carries the frame window for dictionary-free frames and checks
each resolved sequence offset before both generic and BMI2 fast/end-copy
execution. Preserve dictionary behavior.

The scratch module compiles with edition 2021. `cargo package --allow-dirty
--no-verify --offline` produced 43 files, 1.2 MiB uncompressed and 284 KiB
compressed, including the module and license. A fresh standalone Cargo
consumer compiled the unpacked normalized package with no registry fallback.
An explicit three-block frame made from a 900-byte first block, 600-byte
second block and 900-byte match at offset 1,500 decodes under unpatched
0.1.2 even after its advertised window is reduced to 1,024. The patched
unpacked consumer rejects it. An explicit offset-1,024 control passes.
The original and patched encoder produced identical bytes for `hello` at
level 3. Reproduction lives in `/tmp/cod155-explicit.py`,
`/tmp/cod155-explicit-limit.py`, `/tmp/cod155-vendor-probe` and
`/tmp/cod155-vendor-downstream`. These are scratch findings, not product
acceptance or performance qualification.

Request expanded product write scope for `Cargo.toml`, `Cargo.lock`,
`src/lib.rs`, `src/tree_codec/frame.rs`, `src/tree_codec/tests/corruption.rs`,
`docs/specs/CBG-TREE-01/codec-window-proposal.md`,
`docs/specs/CBG-TREE-01/codec-approval.md`,
`docs/specs/CBG-TREE-01/codec-evidence.md`, and a pinned private module
under `vendor/zstd-native-0.1.2/src/**` with its LICENSE and provenance
record. Include that vendor tree in the root package. Remove the external
zstd-native dependency to keep one implementation. Verify exact packaged
source and strict decoder through an unpacked product package and fresh
consumer. Re-run both CPU paths, checksums, size limits, corpus, all existing
tests, package/link checks, unfiltered AST metrics, duplication and
independent performance before the required final review.
