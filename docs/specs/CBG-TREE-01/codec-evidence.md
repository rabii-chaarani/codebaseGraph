# COD-155 · R3/A3 evidence

[Approval](codec-approval.md) · [Scope](codec.md) · [Linear](https://linear.app/codebasegraph/issue/COD-155)

Initial tested product 5730a397bd1d6efaefef9a084701b226d062d0f7 on Linux x86-64,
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
| src/lib.rs | Efferent coupling 34 → 35 at initial D03 | Additive codec API at crate root. |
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

## Strict frame-window correction

The independent reviewer then found that the upstream zstd-native 0.1.2
decoder accepted a resolved match offset beyond the frame's announced
window. Engineering decisions approved the pinned [amendment](codec-window-proposal.md)
in [codec-approval.md](codec-approval.md). The exact upstream source, with
its BSD-3-Clause license and archive SHA-256, is imported as a private
package module at `0b7c86a`. The decoder change and regressions are at
`352fe9f798d88984730eb3314c251f51ca776f07`. The module retains the
upstream encoder and its `std` and CPU dispatch behavior when the product
is built without default Cargo features.

An explicit three-block frame announces a 1,024-byte window yet matches at
offset 1,500. The unguarded product decoder accepted it; the first
regression run failed on that assertion in `/tmp/cod155/red-window2.log`.
The strict decoder rejects it through both slice and streaming APIs, while
an offset-1,024 frame decodes. The targeted green runs are
`/tmp/cod155/green-window.log` and `/tmp/cod155/cpu-window.log`. The latter
also forces generic and, on this BMI2 host, specialized sequence paths,
each through both short and prefetch loops. Fixture hashes and generation
details are in `vendor/zstd-native-0.1.2/UPSTREAM.md`. Seventeen codec tests
passed in `/tmp/cod155/codec-vendor.log`.

To regenerate the fixtures, use libzstd 1.5.7 `ZSTD_compressSequences`
with `random.Random(11)` to draw 900 bytes `a`. For the over-window case,
compress `a + b"0" * 600 + a` with explicit `(offset, literals, match, rep)`
sequences `(0,900,0,0)`, `(0,600,0,0)`, `(1500,0,900,0)`, `(0,0,0,0)`.
Set ZSTD parameter numbers 101, 200, 201, 1008 and 1009 to 11, 0, 1, 1
and 0 respectively. For the boundary case, compress `a + b"0" * 124 + a`
with sequences `(0,900,0,0)`, `(0,124,0,0)`, `(1024,0,900,0)`,
`(0,0,0,0)`, changing parameter 101 to 10. Set byte 5 of each resulting
frame to zero to announce a 1,024-byte window. The scratch ctypes drivers
are `/tmp/cod155-explicit.py` and `/tmp/cod155-explicit-limit.py`.

The package list includes the exact source, license and fixtures. `cargo
package --allow-dirty --no-verify --offline` produced 241 files, 12.6 MiB
uncompressed and 7.9 MiB compressed (`/tmp/cod155/package-vendor-final.log`).
An unpacked product package compiled as a standalone consumer with default
features disabled (`/tmp/cod155/package-consumer2.log`); its own strict
window regression passed (`/tmp/cod155/package-strict-window.log`).
The first standalone resolution attempt failed because Cargo rejected the
existing yanked pin-project-lite version without a lockfile. Supplying the
product's pinned lockfile allowed the offline consumer to compile. This is
the same lockfile used by the product, not a dependency substitution.

The independent external driver passed all 12,082 parser equivalence cases,
270 repeated builds, libzstd 1.5.7 and CLI interop, malformed frames and
collection bounds on the vendored product. Its log is
`/tmp/cod155-independent/vendor-final-results.log`; the linked product
rlib SHA-256 is
`9f084ed16965c9ca05217a4f6306b8a9e1d4dd97d2be0ceb32dd43c2ca0e8113`.
The valid multi-node frame SHA-256 matches the earlier upstream build at
`260b235b23ed585fc27592d970660825e808315b3e824208743c041e40d16e64`.
A separate 220,733-byte Rust source produced identical frames before and
after vendoring, SHA-256
`648e757f772b6e280ae4f852d6a8bb644df6322b0b48a36618a196f34a984838`.

Formatting and strict workspace Clippy passed on the integrated source.
Unfiltered AST metrics reported 1,621 findings, versus 1,284 before the
vendored source; 38 vendor files appear in the output. The settings were
unchanged (`/tmp/cod155/lint-vendor.log`). jscpd 4.0.8 reported 224 clone
pairs and 4,163 duplicated lines, eight pairs involving the vendor tree
(`/tmp/cod155/dup-vendor/jscpd-report.json`). The imported source retains
its upstream unused API; scoped lint allowances are documented in its
provenance record. `cargo tree -e features -i time` still locates time
through Ladybug only (`/tmp/cod155/time-tree-vendor.log`).
Cargo-audit 0.23.0 with the existing `--ignore RUSTSEC-2026-0009`
exception and local advisory database scanned 224 lockfile crates and exited
zero. It reported the same four allowed warnings for cxx, rustix, tokio and
yanked pin-project-lite (`/tmp/cod155/audit-vendor.log`). The former external
zstd-native dependency is absent from Cargo.lock; vendored source provenance
is reviewed separately.

The first two full-workspace attempts stopped during test-binary compilation
when the shared disk filled. Logs are `/tmp/cod155/workspace-vendor.log` and
`/tmp/cod155/workspace-vendor2.log`; these are environment failures, not
product test failures. Old build caches were removed, and a fresh full run
was launched with incremental compilation and debug symbols disabled.

## Receipt-level window regression and vendor qualification

The final frame regression uses a valid 2,508-byte CBGT tree payload from
906 bytes of Rust source, SHA-256
`e969767007e878d3274f779ebcbb09b709d605a7fd2ed6c384f013a7466100f4`.
Its 161-byte match resolves to offset 2,096. The compressed fixture is
1,640 bytes, SHA-256
`098a86c30f98f6b8edf06f099c2191dfb60a13441494661a39a555560be4f919`.
With the original 4 KiB announced window, TreeCodec decodes it. Changing
only the window descriptor to 1 KiB makes TreeCodec reject it even with a
fresh SHA-256 frame receipt. The test uses the public codec and a real Rust
source hash. The unguarded imported product at `0b7c86a` accepted the
over-window frame (`/tmp/cod155/receipt-red.log`); the final regression
passed at `43449b0` (`/tmp/cod155/tree-window-green-final.log`). The decoder
guard now executes once in the shared sequence macro, covering the generic
and BMI2 short and prefetch loops. Its dictionary-free frame limit is set
at both slice and streaming frame starts.

Fixture reproduction starts with the Rust source constructed in
`src/tree_codec/tests/corruption.rs`. Build its tree with TreeCodec and
decompress the frame to obtain the 2,508-byte CBGT payload, SHA-256
`478e165912659c9808e074ab3e26f8363e54634c1903d92747d268235b9a95a2`.
With libzstd 1.5.7 `ZSTD_compressSequences`, set parameter numbers
101=12, 200=0, 201=1, 1008=1, 1009=0 and supply explicit sequences
`(offset, literal length, match length, repeat)` of `(0,900,0,0)`,
`(0,900,0,0)`, `(0,531,0,0)`, `(2096,0,161,0)`, `(0,16,0,0)`,
`(0,0,0,0)`. Bytes 2,331 through 2,491 match bytes 235 through 395.
Use frame descriptor `0x84`, window descriptor `0x00`, and four-byte
little-endian content size 2,508. The four block payload sizes are 630,
585, 375 and 24 bytes. The last fixture byte is the libzstd checksum; no
payload or checksum byte changes when the advertised window changes.
Changing only byte 5 to `0x10` restores the original 4 KiB window for the
positive control. The scratch ctypes generator is
`/tmp/cod155-tree-window-gen.py`; the values above and fixture hash bind
its output without depending on that temporary script.

Engineering_decisions approved the exact [vendor quality
disposition](codec-window-proposal.md) at
`b0414053b602bb0a70f1ab137520eea882890683`; the
[decision record](codec-approval.md) confines it to COD-155. The unfiltered
AST reports use the same `.ast-metrics.yaml` and compare the pre-vendor
product with the pristine exact upstream archive and integrated product:

| Source | Total findings | File/method length keys | SHA-256 of retained log |
| --- | ---: | ---: | --- |
| Pre-vendor product | 1,284 | 1,021 | `ee1769884569fdef47d758bf2e4899e5aa8ada6d026d094c57ba09b9cf260257` |
| Pristine vendor | 350 | 271 | `81d55b4ea5a7fbc4b7335dc6c580b77694b99370fbce29531f4668d659bf8d7c` |
| Integrated product | 1,620 | 1,021 product plus 271 vendor | `b86a9a96afa9fc897e672080962089f30000ea7c9bd7f6e747a64cbf1550366d` |

The integrated vendor has exactly the same 271 length finding keys as
pristine upstream. Thirteen inherited values increased by the exact amounts
listed in the decision; no new key appeared. Product length findings are
unchanged. The 20 file-local `clippy::non_minimal_cfg` allowances preserve
upstream default `std` and non-portable behavior; the root module only
allows unused upstream API. `#[rustfmt::skip]` preserves the imported source
layout under the previously approved vendoring scope. Strict Clippy and
unfiltered duplication checks still apply to the final revision.

The source-final AST rerun found the same 1,620 total findings and the same
271 vendor length keys, with the same 13 approved upper-bound values
(`/tmp/cod155/lint-vendor-final.log`, SHA-256
`a30800a63f70fc9ba25f47d4d61be5e49421c832713a0e7ab3ed43aeb9425d3e`).
The source-final `src/lib.rs` efferent coupling is 36, versus 34 on D02 and
35 at the initial D03 revision, because the approved private vendor module
adds one root dependency. The project-level normalize community finding
disappears after graph reclustering without removal of an application
dependency.
The AST command exits one because of the reported pre-existing and approved
findings. jscpd 4.0.8 produced 224 exact clone pairs and 4,163 duplicated
lines, unchanged from the prior integrated run, with the added test file
counted as one more scanned file (`/tmp/cod155/dup-final-v4/jscpd-report.json`,
SHA-256 `5ad30e06e77f836a0c8560bd0d1a9bff68ea62ba616475e5db28518c78a89f0a`).

The private module cannot run the upstream's 18 external-crate examples as
product doctests. The exact pristine crate archive ran all 18 successfully
in `/tmp/cod155/upstream-doctest.log`; the product doctest gate ran with zero
product doctests and passed after the examples became readable text. The
vendored unit tests remain compiled into the product test suite. The
source comparison and final workspace result bind this equivalent coverage
to the integrated revision.

## Final source and package checks

Source HEAD `f43e3e4f0d8b0f471e2c300171e31746776cd484`, with the evidence
record updated separately, passed the Linux x86-64 full workspace command
above with 1,050 top-level passes, zero failures and two existing ignored
subprocess helpers. Four nested fixture harness invocations also passed; the
raw log sum including those is 1,054. Log:
`/tmp/cod155/workspace-vendor-final.log`, SHA-256
`9bf5f6479258e955e6ae61f4a96a251eb14118657c241a121567d4e03f3f1e70`.
Strict workspace Clippy with the flags above passed
(`/tmp/cod155/clippy-source-final.log`). `cargo fmt --all -- --check`
and `git diff --check` passed. The exact pristine upstream crate separately
passed 114 unit tests and 18 doctests (`/tmp/cod155/upstream-unit.log` and
`/tmp/cod155/upstream-doctest.log`). All 114 original upstream unit test
names also occur as passing tests in the integrated product binary.

`cargo package --locked --offline --allow-dirty --no-verify` produced 243
files, 12.6 MiB uncompressed and 7.9 MiB compressed. Archive SHA-256 is
`8b0d5e49a34b7c2cd1983a503f01a49cb41d34c4dfb4633aefb3783dacca558b`.
The unpacked package's codec and entire vendor source tree are byte-identical
to the worktree, including the new test and fixture. Its no-default-features
receipt regression passed in `/tmp/cod155/package-product-test-final.log`.
The standalone consumer at `/tmp/cod155-product-consumer-final` builds
against that unpacked package with `default-features = false`, decodes the
valid 4 KiB-window tree and rejects the same tree with a 1 KiB window and
fresh frame receipt (`/tmp/cod155/package-consumer-final-locked.log`). The
initial `--locked` consumer attempt required a lockfile refresh for its new
local package path and direct sha2 dependency. Offline resolution using the
product's pinned lockfile succeeded; the subsequent locked repeat passed.
The existing yanked pin-project-lite pin remains unchanged.

The final lockfile audit passed with the existing RUSTSEC-2026-0009 ignore
and four previously allowed warnings (`/tmp/cod155/audit-source-final.log`).

The independent driver was recompiled against source-final product rlib
SHA-256 `27ca79751214c61685c4f35d6d9a2a8247e28919fdabe09f1526600e06087585`.
Its 12,082 build/decode comparisons had zero failures; 270 repeated builds
were identical. System libzstd 1.5.7 and zstd CLI interoperability, malformed
receipts and records, compressed input and collection bounds, ownership and
block boundary checks all passed. The log is
`/tmp/cod155-independent/source-final-results.log`, SHA-256
`3ba8a82ed210e399169ac149f7935a2d1b2d8ba1659cc35b1d2b43561d745239`.

An independent fresh-process comparison pinned each child to CPU 0 on this
Linux EPYC 9V74 host. Each value is the median of 11 single cold decodes,
alternating the pre-guard `0b7c86a` and guarded source-final binaries.
Codec construction, fixture generation and receipt hashing were outside
timing. VmHWM includes process setup. Raw samples and executable scratch
driver are in `/tmp/cod155/cold-compare-final.log` (SHA-256
`c49a86c59a76f9810bc2c73ec727b63f051b01d22ad16cc4354df82232b64067`)
and `/tmp/cod155-cold-compare.py`.

| Fixture | Pre-guard cold decode ms | Guarded cold decode ms | Pre-guard VmHWM KiB | Guarded VmHWM KiB |
| --- | ---: | ---: | ---: | ---: |
| rust-source | 102.538 | 98.316 | 27,688 | 27,672 |
| rust-wide | 276.713 | 276.572 | 35,928 | 35,844 |
| tsx-varied | 423.064 | 410.416 | 44,220 | 44,380 |
| python-repeated | 779.050 | 773.405 | 64,676 | 64,540 |

The guard shows no median cold-decode regression on these four fixtures.
The TSX VmHWM median increased by 160 KiB; its cause is undetermined on this
debug host. The other three guarded peaks are lower. These are debug-build,
single-host checks;
D10 owns aggregate optimized platform qualification.

## Hosted compiler compatibility correction

PR #808's first hosted Rust 1.100.0 Clippy run rejected an unchanged pinned
upstream index loop in `dict.rs` with `needless_range_loop`.
The local Rust 1.98.1 Clippy run had passed. Engineering_decisions approved
the exact [two-statement correction](codec-window-proposal.md) at
`64f4ea219600706a766dfed752786d7fbeaffab0`, recorded in
[codec-approval.md](codec-approval.md). Source commit
`bec4481d570dc6c1700a6f25f224a1644271d91b` iterates over the fixed
three-element repeat array and writes each validated offset to its visited
slot. No lint suppression or CI setting changed. The next hosted Rust 1.100.0
Clippy check passed on that commit; local strict Clippy passed too
(`/tmp/cod155/clippy-dict-final-local.log`, SHA-256
`28c54824a458db1bc40ba9e415fa988a2f8653b162dde3c92881c38ff1b5ef91`).

The five integrated `enc::cdict` tests passed again. They do not directly
exercise a formatted decoder dictionary. An isolated scratch test used a
real libzstd 1.5.7-trained 8,192-byte formatted dictionary, SHA-256
`54267c697d08877790378eee3855f7a08545a431700ba71eb203b9066cbf9105`,
with distinct serialized repeat offsets `[1, 4, 8]`. It confirmed all
three values were parsed in order, then set each serialized slot to zero
and confirmed rejection each time (`/tmp/cod155/formatted-dict-probe.log`,
SHA-256 `25000e3b513f4865c3850d48e3a35a236397af08f104af065a9288d664e35665`).
The scratch test was not added to the approved product source; the focused
reviewer inspected and independently ran it. The changed parser branch
continues to return `InvalidDictionary` for those invalid offsets.

The corrected package contains 243 files and has SHA-256
`2ddefea6801977b4f2a6c22232937ef7ac0a92a37f733a080b4ad0b29fcf04c6`.
Its codec and vendor source trees match the corrected worktree byte for
byte. The unpacked no-default-features receipt regression was forced to
recompile and passed (`/tmp/cod155/package-dict-test-forced.log`); the
standalone locked consumer decoded the valid tree and rejected the
over-window tree (`/tmp/cod155/package-dict-consumer-locked.log`).
Unfiltered AST still reports 1,620 findings with the same 271 inherited
vendor length keys and 13 approved upper-bound values
(`/tmp/cod155/lint-dict-final.log`, SHA-256
`ac5b48cc662bf2daa4ad7f77d8402ad672e03fa2bf0ef1282c2630898158f7a3`).
jscpd 4.0.8 remains at 224 clone pairs and 4,163 duplicated lines
(`/tmp/cod155/dup-dict-final/jscpd-report.json`, SHA-256
`2c4ac6d5ffba6ad4eac24f20cc8e14a291a7ddf7df960991c364a7d269f60be4`).

The corrected full Linux workspace rerun exited zero with 1,050 top-level
passes, four passing nested fixture invocations, zero failures and the same
two ignored subprocess helpers (`/tmp/cod155/workspace-dict-final.log`,
SHA-256 `a795249ea8d5ec94065eba1ca13d71c1176a7ed9031b6a649fb30da7c69524a3`).
The source-final independent verifier linked root rlib SHA-256
`0eab24fc30d46383e7a29b90c1a14cc6dad5fc03bc26314221edbef8ae54d3fe`
and passed all 12,082 corpus cases, 270 repeat builds, libzstd/CLI
interoperability and malformed/bounds checks. Its verifier executable SHA-256
`0fc421ffb2fe63104446875ef51346e54abe0c2c802f843bd696f7562bc072de`
and result log SHA-256
`3ba8a82ed210e399169ac149f7935a2d1b2d8ba1659cc35b1d2b43561d745239`
are byte-identical to the pre-dictionary-loop run: the changed dictionary
path is unused by the product codec's dictionary-free format.

A second idle fresh-process comparison on the corrected revision used 11
alternating single cold decodes per fixture, pinned to CPU 0. Raw log:
`/tmp/cod155/cold-compare-dict-final.log`, SHA-256
`8b64d24cdac17950f17ff110341f30cb038e1d3f21d8fb348e5d093b083da363`.

| Fixture | Pre-guard median ms | Corrected median ms | Pre-guard VmHWM KiB | Corrected VmHWM KiB |
| --- | ---: | ---: | ---: | ---: |
| rust-source | 99.547 | 98.624 | 27,616 | 27,648 |
| rust-wide | 302.781 | 294.423 | 35,884 | 35,864 |
| tsx-varied | 401.022 | 412.079 | 44,248 | 44,312 |
| python-repeated | 792.661 | 765.199 | 64,596 | 64,620 |

The TSX median is 2.76% higher than the pre-guard comparison in this run,
while it was 2.99% lower in the previous run; its cause is undetermined.
The corrected verifier executable is byte-identical to the previous one,
so the dictionary rewrite did not alter the measured codec binary. These
host-specific debug measurements do not replace D10 platform qualification.

The [first hosted check](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/51725320975)
on the corrected source passed Rust 1.100.0 Clippy and the other non-native
gates. Windows integration shards 1 and 2 failed in unchanged coordinator
`graph_health` tests after the transport reported an OS 10054 connection
reset before a complete response was read. These exact tests passed on
[D02's prior hosted head](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/51513940311).
No codec caller or changed source lies on the failing path; the server-side
trigger is undetermined. The hosted native gate remains open pending a clean
retry on the final evidence revision.
