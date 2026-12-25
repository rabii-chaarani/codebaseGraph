# COD-155 · R3/A3 evidence

[Approval](codec-approval.md) · [Scope](codec.md) · [Linear](https://linear.app/codebasegraph/issue/COD-155)

Tested product 5730a397bd1d6efaefef9a084701b226d062d0f7 on Linux x86-64,
Rust 1.98.1. Baseline dev b4cc893f8c65b9c0a5ec7f5e3b7bb8f2c4793d4f
matched the prior parser verification checkout for source, tests and lockfile
(917 passed, two ignored subprocess helpers). The available discovery graph
predates D02. Confirmed the grammar registry and facade in dev source.
TreeCodec is an additive Rust API. D04 must supply trusted compiled grammar
provenance and the source and frame hashes, and enforce the physical size
limit before reading files. No publish, migration, CLI or MCP changes here.

## Coverage

| A3 behavior | src/tree_codec implementation | Executed check |
| --- | --- | --- |
| Path-independent key and receipt | identity.rs, mod.rs, frame.rs | Wrong source, grammar, package collision, fingerprint and receipt. Both entry points reject explicit document formats. |
| Repeatable per-tree frame | dictionary.rs, encode.rs, frame.rs | Parallel builds, libzstd frame boundary, dictionary, size, window, checksum and decompression. |
| D02 equivalence | decode.rs, symbols.rs, records.rs, topology.rs | Direct tree and line map comparison, 12 grammars, JSX, TSX, Unicode, CRLF, 8,000 levels, recovery and punctuation. |
| Reject damaged artifacts | frame.rs, reader.rs, budget.rs, decode.rs, records.rs, topology.rs | Renewed receipts after malformed frames and valid recompressions of invalid data. Varint, range, ancestry, child count, flags, spelling role, memory and trailing byte checks. |

The first test build failed with E0432 for the missing TreeCodec.
Two additional tests exposed interchangeable named and anonymous spellings.
The registry now distinguishes them. Independent malformed C input exposed
a native ERROR leaf with zero recovery cost. The regression failed with
InvalidInput until decoding preserved error and has_error independently.
All 12 new tests passed. The existing parser and generation tests are intact.
The latter still protect the live pre-cutover implementation.

## Reproduction

Use the [baseline](baseline.md) extension setup and an isolated test home.
The Linux runner used a child subreaper around cargo test to reap orphaned
helper processes. No product process handling changed.

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cargo test --locked --offline --lib tree_codec
cargo test --locked --offline --workspace --no-fail-fast -j 3
cargo fmt --all -- --check
cargo clippy --locked --offline --workspace --all-targets --all-features -- -D warnings -D dead_code -D unused_imports -D unreachable_code
cargo tree --locked --offline -e features -i time
cargo audit --no-fetch --ignore RUSTSEC-2026-0009
ast-metrics lint --config "$AST_CONFIG" .
jscpd --gitignore --silent --reporters json --output "$REPORT_DIR" .
```

Formatting and Clippy passed. The CI audit exception applies because time
parsing is absent. The local advisory database reported the same four
warnings for cxx, rustix, tokio and pin-project-lite. Cargo.lock adds only
zstd-native 0.1.2+zstd.1.5.7. Repository jscpd retained 227 clone pairs
and 4,684 duplicated lines, with none involving the codec.

## Independent checks

A downstream Rust harness linked the debug library and compared 12,082
build/decode results with parse_named_tree, including 1,000 seeded mutations
per grammar. Zero mismatches. Thirty serial and eight groups of thirty
parallel builds matched byte for byte. System libzstd 1.5.7 and the zstd
CLI decoded the same frame. The reader accepted independent level 3
recompression and rejected malformed payloads with fresh checksums.
External probes also rejected a compressed input above 64 MiB and decoded
collections above 256 MiB. The frame and raw buffer limits are separate
from collection capacity and native parser memory.

## Quality decision on the integrated revision

The first independent method review counted both ends of the allowed
size range and found 11 decisions in frame expansion. Commit
4a60a60e08287c3073f93e0988c31fa85655a5a7 extracts header and extent
validation before allocation. The second review counted five decisions
in expand and six in validated_size. The maximum at that revision was
eight in preview validation. Independent checks used gpt-6.2-sol high.

The unfiltered AST run exits nonzero with 1,284 findings versus 1,269
on dev. No settings or suppressions changed. File and method length
counts are unchanged (53 and 639 physical, 86 and 244 logical).
The same 23 project findings remain. The following table accounts for
every changed file finding under the [D03 amendment](codec.md). CC is
the reported file cyclomatic complexity including Rust error propagation.
MI is the maintainability index. Thresholds are CC ≤10 and MI ≥85.

| File | Result | Reviewed responsibility |
| --- | --- | --- |
| src/lib.rs | Efferent coupling 34 → 35 | One private module declared at crate root. |
| src/parser/tree_sitter.rs | CC 11 | One registry resolution with shared admission. |
| budget.rs | MI 60 | Checked capacity multiplication and accounting before allocation. |
| decode.rs | CC 38, MI 46 | Coordinate records, dictionary references and line deltas. |
| dictionary.rs | CC 14, MI 48 | First-use string IDs and bounded unsigned encoding. |
| encode.rs | CC 29 | Emit node and insertion sequences from the parser. |
| frame.rs | CC 28 | Verify receipt, bounds and single-frame extent before expanding. |
| mod.rs | MI 64 | Public values and build/decode entry points. |
| reader.rs | CC 30, MI 45 | Checked slice reads, canonical numbers, structural coordinates. |
| records.rs | CC 46 | Resolve typed fields, recovery flags and bounded previews. |
| symbols.rs | MI 74 | Resolve borrowed names by grammar and role. |
| topology.rs | CC 31, MI 59 | Iterative ancestor stack checks parent, count and containment. |

Unqualified paths above are under src/tree_codec. The unfiltered run
used the supplied .ast-metrics.yaml. Cloud log /tmp/cod155/lint SHA-256
ee1769884569fdef47d758bf2e4899e5aa8ada6d026d094c57ba09b9cf260257.

## Independent cost check after refactoring

At 4a60a60 the 12 codec tests, formatting, workspace Clippy, independent
corpus, external frame and limit checks all passed again. The initial
preflight rejected 7,735 of 12,082 cases, including the C ERROR leaf.
An earlier scratch driver also reported a trailing command error after
writing all timing samples. The final downstream driver ran unchanged
and exited zero. Python independently confirmed the key and receipt.
The debug library SHA-256 was
6a9466d4e35c7bc835ce7c9edd1d33819e8e8d8f87f7684214fc7d7b1d325b23.

The verifier pinned separate processes to one EPYC 9V74 logical CPU,
dropped two warmups and recorded eleven wall-clock samples per phase.
VmHWM includes process setup. Build includes parsing. The Rust source
is src/api/lifecycle.rs at the dev baseline. The other fixtures cover
100,000 arguments, varied TSX and repeated Python. Raw Cloud evidence
and the rerunnable driver are in /tmp/cod155-independent (build4-results.log,
build6-results.log, README.md, run.sh). These are debug measurements on isolated files.
D10 still owns the optimized aggregate workspace and platform measurements.

Final measurements after the review corrections at 362773d follow.

| Fixture | Source bytes | Nodes | Payload → frame bytes | Window bytes | Parse/build/decode median (ms) | Setup/parse/build/decode VmHWM (KiB) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| rust-source | 220,733 | 32,160 | 438,078 → 194,474 | 438,078 | 181.39 / 269.97 / 122.15 | 14,612 / 39,636 / 51,164 / 27,608 |
| rust-wide | 200,018 | 100,009 | 1,567,304 → 500,884 | 1,567,304 | 971.21 / 1516.10 / 364.71 | 16,560 / 97,940 / 111,864 / 37,688 |
| tsx-varied | 647,560 | 140,001 | 1,967,649 → 580,880 | 1,967,649 | 550.92 / 856.17 / 452.44 | 20,736 / 97,548 / 106,728 / 43,992 |
| python-repeated | 1,124,890 | 272,001 | 3,567,822 → 691,620 | 2,097,152 | 1181.07 / 1921.48 / 979.95 | 20,792 / 185,728 / 189,256 / 64,484 |

## Workspace result

The Linux workspace run started on 5730a39 and finished with 929 passes,
zero failures and two existing ignored helpers. The sole intervening product
diff is the frame helper extraction at 4a60a60. Repeated all affected
checks there, including the twelve codec tests, independent verification
and quality controls above. Workspace log /tmp/cod155/workspace.log.
Hosted checks on the PR head and the delegated merge decision are separate.

The corrected product at 362773d4fee1dd3bffab9177cd3b9536b754d9aa
passed a full Linux workspace rerun with 933 passes, zero failures and
two existing ignored subprocess helpers. The log is
/tmp/cod155/workspace6.log with SHA-256
c71a62a2f38f6acb7ae4f96f93a9c19862cccc44b0af15a01bda0122feb28bae.

## Corrections after integrated review

The first review of 206637f identified a missing block extent check and
inconsistent missing-node ownership. Four new tests failed before the fix.
At 362773d4fee1dd3bffab9177cd3b9536b754d9aa the reader checks every
declared block size against the smaller of the announced window and
128 KiB. Missing nodes must be leaves and cannot own inserted punctuation.
A linear scan rejects insertions strictly inside a retained sibling while
allowing shared endpoints. The AST table above reflects these corrections.
The earlier reviewer session ended before its verdict. A new independent
review is required on the resulting integrated diff.

The corrected product passed all 16 codec tests, formatting, workspace
Clippy and independent quality checks. The highest product decision count
is eight. The independent verifier reproduced all four failures on the
previous binary and confirmed rejection on the corrected one. Raw and
RLE blocks passed exactly at the 1 KiB fixture window and 128 KiB block
limit and failed one byte over each. Valid boundary insertions passed.
All 12,082 comparisons and 270 repeated builds passed again. Final driver
logs in /tmp/cod155-independent are build6-targeted-red.log and
build6-results.log. Debug library SHA-256
8ccc79c7d0290836b61adbdbbff5455a478a143acfe3ca4475951b8862476470.
