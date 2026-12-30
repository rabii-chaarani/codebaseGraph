# COD-155 · Binary named trees

D03 implements [COD-155](https://linear.app/codebasegraph/issue/COD-155),
R3/A3 of [CBG-TREE-01](https://github.com/rabii-chaarani/codebaseGraph/blob/09da569efb960db4086c1656e7b45ec812a588a6/docs/specs/CBG-TREE-01/spec.md).
Start from main cbf92991364f710e8d06c2a94a0ec857ebf15e9e (D02).
The coordinator owns Cargo.toml, Cargo.lock, src/lib.rs (module),
src/api/mod.rs (exports), src/parser/tree_sitter.rs and its grammar.rs (registry access),
src/tree_codec/mod.rs, identity.rs, frame.rs, encode.rs, decode.rs,
reader.rs, symbols.rs, topology.rs, budget.rs, dictionary.rs, records.rs,
tests.rs, tests/roundtrip.rs and tests/corruption.rs
in that module, and codec.md, codec-approval.md and codec-evidence.md here.

Build from UTF-8 through the D02 parser. D04 supplies the exact grammar
fingerprint as trusted provenance (canonical options are empty), binds the profile and source digest
in its manifest and stores SHA-256 of the whole frame. Expose a key
calculation independent of parsing for reuse. Hash a domain-separated tuple
with little-endian u64 lengths for format, source SHA-256, profile language, resolved registry language, grammar
SHA-256 and options. Decode offline with the expected identity and receipt,
resolving static names from the same grammar registry. Fail closed on
invalid data and leave rebuilding to the writer. No file I/O, changes to
existing tests, publication, query, migration or legacy path changes.

Use zstd-native =0.1.2 (1.5.7) to avoid Ladybug static symbol conflicts,
with pledged content size, checksum and fixed slice decode. Verify interoperability with libzstd. Pin the backend by vendored source as specified below. Level 3, single thread, 2 MiB window maximum. Change format
identity for incompatible encoder changes. Cap compressed input at 64 MiB,
raw payload at 128 MiB and decoded collections at 256 MiB per artifact.
Account for preview copies, symbols, line starts, nodes and diagnostics.
Use checked accumulation and fallible reservations before expansion.
These are separate limits, excluding native parsing and allocator overhead.

Versioned magic and tree key precede canonical unsigned u32 varints.
Encode source length, delta line starts, preorder nodes with relative
parents, child counts, subtree lengths, native child indices, start and
length, flags and first-use interned kinds, fields and leaf previews.
Derive lines and retained sibling ranks. Preserve anonymous insertions.
Reject malformed ranges, references, topology, flags, checksums, limits,
overflow, truncation, concatenation and trailing bytes before exposure.

Start with failing A3 tests. Compare with A2 trees for all grammars, recovery,
empty, deep, Unicode, CRLF, JSX and TSX. Compare repeated and parallel frames
and exercise malformed envelopes and decoded data with renewed receipts.
Check formatting, workspace tests, strict Clippy, audit, AST metrics, jscpd,
callers, independent correctness and cost measurements and fresh adversarial
review before handoff to main. No release or deployment.

Resolve the profile through D02 including package collisions and reject
explicit Markdown and MDX. Verify the expected key against this resolution
before returning any tree. Include ERROR in grammar spellings. Raw child
indices can repeat through anonymous ancestors. Offline checks cover
structural invariants. Source boundaries and semantic agreement with the
original input require the trusted build and inventory.

## D03 amendment · local quality and admission ownership

Include src/parser/tree_sitter/named.rs to share the existing explicit
Markdown and MDX admission check across parsing and codec selection.
Preserve error categories, rejection of conflicting known profiles, alias support, TSX precedence and legacy behavior.
Run the unchanged parser tests and verify conflicting profiles at both entries.

For COD-155 alone, retain the unfiltered AST report and compare with D02.
Require no new method or file length violations (physical and logical).
For residual file-wide cyclomatic complexity, maintainability index and
module coupling, document each finding and require independent semantic
review. Count actual decisions per method including validation predicates,
compound branches and failed checks. Exclude only mechanical propagation
of an existing error with the Rust question mark operator. Keep at most
ten per method. No change to tool configuration, CI, duplication, audit,
dead code checks or adversarial review. This exception to the execution
brief ends with D03.

## Main revision 2 · proposed for Engineering Decisions

The maintainer selected sequential PRs to main. This brief supersedes the
dev baseline of [#808](https://github.com/rabii-chaarani/codebaseGraph/pull/808).
Use [the historical D03 implementation](https://github.com/rabii-chaarani/codebaseGraph/tree/a160295bd55d0fe31eef2a0a03231bfcef864789)
as porting input only. Retain its exact vendor/zstd-native-0.1.2/** tree,
including license and fixtures, private module and package inclusion.
Adopt the [window fix and bounded vendor quality disposition](https://github.com/rabii-chaarani/codebaseGraph/blob/a160295bd55d0fe31eef2a0a03231bfcef864789/docs/specs/CBG-TREE-01/codec-window-proposal.md)
for this tree only, including the dictionary compatibility correction.
This revision governs delivery to main. Keep main's existing parser registry
and share its named profile validation. Return the selected canonical name
alongside the grammar for key derivation. Test conflicting language/package
rejection and compare the same custom alias with two distinct valid packages.
Preserve every existing main test and legacy lookup. No dev mutation.
Record evidence against the resulting main-based snapshot and require
independent verification, final and adversarial reviews and required CI.

## Main revision 2.1 · proposed unused declaration correction

On c534364 the additional workspace lint group -D unused rejects the
redundant module-local extern crate alloc at vendor/zstd-native-0.1.2/src/mod.rs
line 68. Remove only that declaration from the pinned vendor tree and document
the delta in vendor/zstd-native-0.1.2/UPSTREAM.md. Keep the root alloc import
used by module children. No other upstream change, lint exception, behavior
or format change. Recheck strict Clippy including -D unused, package,
codec, parser and vendor tests, independent evidence and integrated gates.
The coordinator owns these two paths and the D03 approval and evidence records.

## Main revision 2.2 · proposed compression terminology clarification

[CodeQL on 0a641da](https://github.com/rabii-chaarani/codebaseGraph/runs/162936447425)
flagged two zero values in the row match finder as cryptographic salts.
The dictionary table uses an unmodified hash, while a reused table mixes
previous row hashes into the next lookup. Both select compression matches.
Keep the upstream zero initializers and bit operations byte-for-byte.
Use row_hash_seed and row_hash_accumulator for the two private fields,
advance_row_seed and clear_row_seed for their methods, seeded_hash and
seeded_hash_at for the lookup functions and seed for local values and
arguments. The coordinator owns identifier-only changes in
vendor/zstd-native-0.1.2/src/enc/{fast,lazy,compress,cdict,row}.rs
and attribution in UPSTREAM.md, plus D03 approval and evidence.
Preserve upstream comments and verify reversible renaming against 0a641da,
byte-identical frames, tests, package, independent review and hosted CodeQL.
No waiver, suppression, workflow or algorithm change.
