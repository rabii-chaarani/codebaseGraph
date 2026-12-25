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
