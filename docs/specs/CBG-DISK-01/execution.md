# COD-148 execution brief

[COD-148](https://linear.app/codebasegraph/issue/COD-148) implements
[CBG-DISK-01 revision 0.1](https://github.com/rabii-chaarani/codebaseGraph/blob/2cc9cb5c6d6d6c66c1e96b9a69cd06b8c3179707/docs/specs/CBG-DISK-01/spec.md)
against 5.2.0 main at `39ecad3eea8b028c2578aea58c63df0eb49b6b33`.
The [backlog decision](https://github.com/rabii-chaarani/codebaseGraph/blob/c4cd86a53b0421393e946ce20ff3760e626722b5/docs/specs/CBG-DISK-01/approval.md)
covers the requirements. The maintainer requested implementation of COD-148 through
COD-151 in separate PRs, then delegated technical approvals to the engineering
decisions agent and directed work to proceed without waiting for Scryer or wiki.
The maintainer retains closure, merge and release authority.

## Engineering decisions

The engineering decisions agent approved these choices in the COD-148 work session.
The coordinator owns this change. Verification and review are independent.
Keep the existing storage lifecycle and schema rebuild rules. No changes to
COD-128, explicit build policy, coverage, eviction, public options or graph formats.

- **D01-A1, R1/R3, resp-234.** Keep the payload name and bind version 3 to
  `zstd-native 0.1.2+zstd.1.5.7`, level 3, single-threaded compression per independent
  frame, a pledged length, checksum and a maximum 2 MiB window. Use a new
  identity for incompatible encoder changes. Compare repeated writes, parallel
  builds, independent decoding, typed data and physical receipts.
- **D01-A2, R2/R4, resp-235/270/238.** Read v2 and v3. Rebind compatible v2
  partitions only when building a candidate, recompute digests, and publish
  through existing guards. Compare no-op, edit, mixed, schema upgrade, managed,
  Direct and clean results. Downgrade by rebuilding into a separate clean 5.2.0
  destination while retaining the original store.
- **D01-A3, R3/R4, resp-108/109/232.** Exercise corrupt, truncated, suffixed and
  oversized frames, I/O failures, conflicts, source changes, interruption,
  cancellation and retries. Preserve the last good publication.
- **D01-A4, R2/R4, resp-233/234.** Keep physical digests and identity checks.
  Replay certified witness spans lazily using a budgeted 64 KiB window.
  For proof and projection, decode once per scan into a private anonymous
  temporary file using tempfile 3.23.0. This adds one scratch descriptor and
  up to one decoded partition on the temporary filesystem per concurrent
  scan. Each scan closes its handle before the next. The three source payload
  limit stays unchanged. A scratch I/O failure blocks the scan. No scratch
  file or logical offset can establish physical identity.
  Check live leases and runs, release, then repeat maintenance. Preserve ambiguous
  entries. No new collection authority.
- **D01-A5, R5, resp-234.** Compare matched frozen 6,435-file builds. Require
  at least 85% logical savings. Record physical allocation, protected v2 bytes,
  total store, elapsed time, peak disk and memory, cold, migration and warm runs.
  The 6,420-file Cloud checkout supplies preliminary evidence only.

## Write scope

- Cargo.toml and Cargo.lock, src/artifact_store.rs, artifact_store keys and
  envelope modules, new codec and frame tests, execution parallel planner and
  cache migration, legacy association projection, validation and witness reads.
- The delegated fixture decision covers decoding and reframing for
  `artifact_store_rejects_prior_format_envelopes`,
  `corrupt_existing_artifact_is_preserved_on_prepublication_failure` and
  `dc_legacy_cache_projection_rejects_a_duplicate_entry`. Keep every assertion
  and the original invalid semantics inside otherwise valid v3 frames.
- Record exact changed paths with final evidence. Run workspace checks, lint,
  repository duplication and dead-code checks, independent correctness and
  performance verification, then fresh adversarial review before PR handoff.
- The fourth fixture adjustment sets the optional decoded length to absent
  in the legacy checkpoint test. The v2 certificate remains CGLGCF01. V3
  uses CGLGCF02 with the decoded length inside the checksummed record.
  The engineering decisions agent approved this and the scratch strategy
  after the restart failure and review of repeated decompression costs.

## Preliminary Linux evidence

The independent verifier used debug binaries on the same Linux filesystem
with Direct destinations and FTS disabled. These results apply to the
listed revisions only. The frozen Mac reference and ranked search were
unavailable. Different load and sampling intervals preclude speed claims.

| Scenario | Baseline 39ecad3 | Candidate 7468148 |
| --- | ---: | ---: |
| Five source files, cold cache bytes | 2,765,395 | 186,097 |
| Cold cache allocated bytes | 2,781,184 | 196,608 |
| Store allocated bytes, observed peak and final | 43,159,552 | 40,574,976 |
| Elapsed seconds | 585.585 | 423.924 |
| Peak RSS in KiB | 221,724 | 217,568 |
| Ten source files, prepublication cache bytes | 18,486,448 | 1,429,525 |
| Prepublication cache allocated bytes | 18,522,112 | 1,454,080 |

- **A1/A5** The five-file build saved 93.27% of logical cache bytes.
  Both outputs reopened with 1,349 nodes, 2,554 edges and identical ordered
  40-row query results. In the ten-file comparison, parsed rows matched after
  rebinding, all 20 receipts matched physical lengths and SHA-256, and
  Zstandard 1.5.7 reproduced every candidate frame with
  `-3 --check --single-thread --stream-size=<decoded_bytes>`. The largest
  decoded partition was 11,211,831 bytes. The baseline database worker failed
  its inheritance acknowledgement, limiting that comparison to cache files.
- **A2/A3** On 706d87c, unchanged watch preserved v2 and v3 cache hashes and
  modification times without database writes. A one-file edit reused four
  partitions and rebuilt one. It retained all five v2 files and matched the
  control query and counts. The migration took 330.112 seconds and 215,060
  KiB peak RSS. Sampled store allocation peaked at 75,718,656 bytes and
  ended at 48,558,080 bytes including interrupted-run data. The interrupted
  migration preserved the v2 manifest and payloads.
- **A4** The restart regression initially rejected valid decoded offsets
  beyond compressed length. The certificate fix passed the three-source
  restart test on 706d87c. A full two-pass migration with a held reader and
  a live run still needs qualification.

## Collector qualification follow-up

On 6424547 the three canonical-only tests and the genuine multileaf test
failed at the two producer JSON reads in
`tests/support/storage_maintenance/collector.rs`. The engineering decisions
agent approved sharing a test-only v3 read at those sites. Each caller retains
its original key, root, observation order and assertions.

The former-default Direct retirement test reproduced a stack overflow in
`zstd_native::huf::HufDt::new` during certificate replay. Symbolizing the
Linux debug test crash with addr2line traced the call through HufTable,
Entropy and BlockDecoder construction. Optimizing that dependency in the workspace fixed the
repository test but Cargo ignores dependency profile settings in embedding
applications. Independent review identified this gap. The engineering
decisions agent approved removing the override and opening a certified v3
cache key before the native DATA scratch in mixed witness comparisons.
The comparison reverses the successful ordering when swapping arguments.
The 256 KiB worker stack, cleanup charges and profiles are unchanged.

With the unoptimized codec the Direct retirement and explicit rebuild test
passed in 137.74 seconds. An independent opt-level 0 caller linked the same
library and ran CodebaseGraphApi on both retained crash fixtures. Each
retired eight Direct files, preserved managed files, source, lock identity
and the ordered query, and returned the expected rebuild-required error
on the retired destination. Elapsed times were 77.011 and 45.566 seconds,
peak RSS 200,936 and 200,432 KiB and retired allocation 6,778,880 and
6,782,976 bytes. Both former cache roots retained their canonical payloads
and reported partial observations. This qualifies Direct bundle retirement
only. The collector fixture corrections passed the three canonical-only
tests, genuine multileaf and prepared temporary tests on 0fd9d5f.

## Paired Cloud replay and migration follow-up

At `519b9e5b0fe945193ba25eeee406ce9498ce9cf7` the offline D01-A1/A5
replay covered all 6,420 referenced partitions in Cloud generation
`612-1797821106961834873-1`. The SHA-256 of the original manifest was
`8d9bec71ad042bf0d3a7b66229f71501c4ae564f0d4b300a1386596bba06d14c`.
Hash the source bytes from `git archive 39ecad3` by manifest path. All
6,420 matched. The SHA-256 of the sorted compact JSON map from path to
content hash was `eb8cbea9d826f730aafa302c461399632433ab4cceacbe78aa87f52aa40a961a`.

| Payload measure | v2 bytes | v3 bytes | Reduction |
| --- | ---: | ---: | ---: |
| File length | 6,037,674,483 | 470,819,328 | 92.20% |
| Allocated (st_blocks × 512) | 6,050,897,920 | 483,958,784 | 92.00% |

Use the manifest parser version and ontology, built-in language profile,
original path, repository identity and source hash for both keys. Open
the referenced legacy payload with the production reader. Recompute
the v2 key and digest and serialize the pretty JSON envelope into
scratch. Its SHA-256 must match the stored bytes. Then rebind the
partition entry key, recompute the digest, write and sync the v3 file
and reopen it with the production reader. Every key, byte comparison
and reloaded digest passed. The serial replay took 16,575.29 seconds.
The inventory SHA-256 was
`a4016c436591cefe35954839dcb7c17a30bcf9b7e646ba8c6cef1362bb5e28d9`.

The unchanged Cloud store occupied 9,310,146,560 allocated file bytes
counted once per device and inode, including 3,259,244,544 for generations
and 4,096 for other controls. All v2 data remained in place. The v3 trial
used separate scratch. This measures the codec on existing inputs and
does not establish a replacement store size, paired cold build times,
post-collection allocation or the pinned 6,435-file Mac result.

D01-A2/A4 independent Linux tests preserved a v2 no-op. One managed
edit reused one partition and rebuilt one. The migrated graph matched
the clean build on 225 ordered nodes, 280 endpoints, ranked responses
and six search files. A Direct warm build reused both keys. Two managed
warm attempts hit guarded startup rejection and preserved the graph.
Old keys survived the held reader and run. After release, repeated
maintenance attempts on the earlier candidate still retained both v2
keys and the prior generation. The delegated engineering decision
authorized recognizing the exact mandatory manifest resource lock in
generation discovery. Unknown names remain protected and discovery
does not itself confer removal authority.

### D01-A4 managed retirement order

On a fresh paired Linux migration with the run released on pointer
replacement, the generation retired at maintenance call 43. Both run
roots had disappeared by call 2,343. After 2,599 calls, 85 phase roots
still needed the missing parent receipt. The final 128 calls each
charged 36 entries and removed nothing. Both old keys remained
(131,072 allocated bytes). Previously orphaned evidence stays protected.

[Retirement ordering](retirement-order.md) defers fresh managed run
root removal while the phase registry is populated or unsafe. Two new
selection regressions failed before the change and passed at 197fa6e,
along with five related guard and replay checks. At 771d3fc the
registry observation moved into its own module for complexity lint.
Selection tests alone cannot establish two-pass collection or the
reference-store result.
