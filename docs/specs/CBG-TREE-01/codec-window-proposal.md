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

## Proposed vendor quality disposition for COD-155

The D03 execution brief requires zero new AST file or method length findings.
The private source import needs a pinned, vendor-only interpretation of that
gate. This proposal does not change the product threshold, tool settings,
global exclusions, or any D04 requirement. It is pending a separate decision
from engineering_decisions.

The exact pristine archive is `zstd-native-0.1.2+zstd.1.5.7.crate`, SHA-256
`e0e4ce426b3d029f8360d36e07399180b1249ff017ed8a97ee031207e80df43f`.
Run the same AST tool and `.ast-metrics.yaml` unfiltered on the pristine
38-file source, the pre-vendor product, and the integrated product. The
retained reports are `/tmp/cod155/lint-pristine-vendor.log`,
`/tmp/cod155/lint`, and `/tmp/cod155/lint-vendor-amendment.log`. They report
271 vendor file/method length finding keys in both pristine and integrated
source. The pre-vendor and integrated product each have 1,021 such keys.
There are no new finding keys. Thirteen inherited vendor findings have
larger values, so request approval for these exact COD-155 deltas:

| Upstream path | Rule and symbol | Pristine | Integrated |
| --- | --- | ---: | ---: |
| `src/block.rs` | physical file length | 1704 | 1719 |
| `src/block.rs` | physical `sequences_body` length | 72 | 73 |
| `src/block.rs` | physical `sequences_long_body` length | 116 | 117 |
| `src/decoder.rs` | logical file length | 129 | 130 |
| `src/enc/dfast.rs` | physical file length | 1622 | 1623 |
| `src/enc/fast.rs` | physical file length | 2999 | 3000 |
| `src/enc/lazy.rs` | physical file length | 2536 | 2537 |
| `src/enc/params.rs` | physical file length | 628 | 629 |
| `src/enc/row.rs` | physical file length | 677 | 678 |
| `src/enc/seq_store.rs` | physical file length | 921 | 922 |
| `src/enc/sequences.rs` | physical file length | 601 | 602 |
| `src/fse.rs` | physical file length | 1009 | 1010 |
| `src/stream.rs` | logical file length | 384 | 385 |

The block and decoder changes are the frame-window guard, its tests and
private-module linkage. The stream change preserves the upstream default
direct-buffer behavior after edition-2021 let-chain conversion. The
one-line encoder and FSE increases come from file-local Clippy attributes.
The other inherited findings keep their pristine values. The source was
imported to retain the pinned encoder and strict decoder in one package;
refactoring its unrelated long functions would obscure provenance and add
behavioral risk. Scope this disposition to `vendor/zstd-native-0.1.2/src/**`
for COD-155 only and keep all reports visible.

Twenty vendor files each use the file-local
`#![allow(clippy::non_minimal_cfg)]` attribute: `block`, `cpu`, `decoder`,
`error`, `fse`, `huf`, `mod`, `stream`, `enc/bitwriter`, `enc/dfast`,
`enc/fast`, `enc/lazy`, `enc/mod`, `enc/mt`, `enc/params`, `enc/row`,
`enc/seq_store`, `enc/sequences`, `enc/stream`, and `enc/table` (all `.rs`).
These preserve the pinned source's default `std` and non-`portable` branches
when its feature predicates become constant in a private module. The root
module has a scoped `dead_code, unused_imports` allowance for imported API
that the product does not call. No other Clippy allowance is requested.
Require strict workspace Clippy to pass and independently review these
allowances against the upstream source.

The 18 upstream standalone `zstd_native` examples remain readable but use
text fences because this private module has no external crate by that name.
Upstream unit tests and product tests remain executable; run the root
doctest gate to confirm that no product doctest was lost. An executable
codec regression with a valid tree, over-window match and fresh SHA-256
receipt verifies the owning boundary. Require the full workspace suite,
unpacked package consumer, independent corpus and cold-decode benchmark
on the final snapshot before PR handoff.

## Proposed CI compiler compatibility correction

PR #808's hosted Clippy job uses Rust 1.100.0 and reports a newly introduced
`needless_range_loop` lint at the imported upstream dictionary parser's
three-repeat-offset loop (`vendor/zstd-native-0.1.2/src/dict.rs:90`). The
local Rust 1.98.1 Clippy run passed; the hosted check is the red test. This
lint was not among the approved vendor allowances, and the required CI gate
cannot pass at the reviewed revision.

Recommend changing only `for i in 0..3` to `for rep in &mut ent.rep` and
`ent.rep[i] = r` to `*rep = r`. The loop still reads and validates three
little-endian offsets in order, advances `p` after each read, and returns
`InvalidDictionary` before storing an invalid value. No dictionary format,
API, dependency, frame, or product behavior changes. Keep all existing
dictionary tests and rerun strict Clippy under the hosted compiler, the
full relevant test suite, package/consumer checks, source attribution,
unfiltered AST and duplication mapping, and focused independent review.
No new lint allowance is proposed. Alternatives are a narrowly scoped lint
allowance, which would grow the approved suppression set, or pinning CI to
the older compiler, which would miss future compiler checks; neither is
recommended. Scope this correction to COD-155 and `dict.rs` plus evidence.

Decision status: pending engineering_decisions approval of this exact
committed proposal. The earlier quality disposition remains unchanged.
