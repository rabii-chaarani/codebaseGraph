# CBG-DISK-01 · Compress the parsing cache with Zstandard level 3

| Proposal | Revision 0.1 · 22 December 2026 |
| --- | --- |
| Canonical path | `docs/specs/CBG-DISK-01/spec.md` |
| Source baseline | [main at 39ecad3e](https://github.com/rabii-chaarani/codebaseGraph/tree/39ecad3eea8b028c2578aea58c63df0eb49b6b33) · 5.2.0 |
| Authority | Scryer documentation change `chg-6bnpdz` · Graph Store `node-88`, Execution Planner `node-68`, Materialization API `node-56` |
| Decision and closure | Repository maintainer. Proposal only. Record the Linear link, exact revision and human decision separately. Implementation, qualification and closure remain open. |

## Outcome and evidence

A developer should be able to reuse parsed files across builds with much less persistent state and identical graph results. On the observed Mac, the active manifest referenced every one of the 6,435 cache keys. Deleting older generations would leave this cost intact.

On generation `82507-1797888710626746000-1`, the 6,435 v2 JSON files occupied 6,040,805,425 logical bytes. Zstandard 1.5.7 at level 3, one independent frame per file, produced 471,129,947 bytes. Decompressed batches matched the original bytes by SHA-256. This predicts about 5.19 GiB saved with 4 KiB rounding. The test used existing files in memory. It did not exercise a new product reader, migration, cleanup or end-to-end performance.

## Contract

Preserve [storage recovery](../../../knowledge/architecture/graph-storage-lifecycle.md), [materialization](../../../knowledge/architecture/materialization-pipeline.md) and [disk cleanup](../../../knowledge/architecture/graph-disk-cleanup-contract.md) DC-S1-R5 and DC-S3-R1–R3/R7–R8. This scope excludes database and search formats, source selection, graph semantics, new public options, new eviction rules and the alternative store proposed in [COD-128](https://linear.app/codebasegraph/issue/COD-128).

| Requirement | Observable behaviour |
| --- | --- |
| D01-R1 | For each newly persisted raw partition, write one independent Zstandard level 3 frame containing the versioned JSON envelope. Use v3 keys distinct from v2, with the same source, parser, profile, repository and ontology identity inputs. Use one canonical payload per key. Identical inputs under one writer format must produce byte-identical results. Bind any incompatible encoder change to a distinct identity. |
| D01-R2 | Opening, querying, planning and unchanged refreshes leave v2 state untouched. During the next build that actually publishes a generation, reuse valid compatible partitions without reparsing, including v2 inputs. Rebind the embedded key and recompute the digest for v3. Publish the new references only with the complete candidate. Honour existing schema-upgrade rebuild rules. Readers accept referenced v2 and v3 entries during transition. |
| D01-R3 | Stream encoding and decoding. Enforce the writer's supported frame and window bounds before allocation, verify decoded length and consume exactly one frame with no suffix. Never trust a declared size for allocation. Preserve existing large-input support and fallible memory accounting. Validate format, both keys, source identity, language, partition digest and row consistency. Bind origin evidence to the actual stored bytes. |
| D01-R4 | Apply one format contract to managed and Direct builds, transient conflict copies, planned reloads, manifest checks, inspection, recovery and collection. Preserve existing lease, confinement, cancellation, durability and publication rules. Collect proven obsolete v2 data only through existing maintenance after all protecting references clear. Unknown, conflicting and unproven data stays protected. |
| D01-R5 | On a frozen copy of the reference input, reduce total logical bytes of current cache payloads by at least 85% against a matched v2 build. Report allocated cache and whole-store bytes separately, including any deferred v2 data. Publish cold build, migration, warm reuse, memory and peak disk measurements alongside the result. |

## Failure and recovery

Treat a missing or malformed cache entry as a miss when a verified source can be rebuilt. Preserve the existing per-run fallback only for a canonical payload conflict. Reject truncated, extra, corrupt or mismatched frames. A missing required reload, I/O error, unsafe path, failed validation or cancellation must preserve the last valid publication and its protected inputs. Surface the primary failure. Retrying after restart must converge without replacing existing bytes under a reused key. An older writer must never have to interpret v3 as v2. Qualify downgrade behaviour against a clean rebuild before rollout.

## Acceptance and verification

| Criterion | Requirement and Scryer claim | Given / when / then and method |
| --- | --- | --- |
| D01-A1 | D01-R1, R3 · resp-234 | Given small, large and non-ASCII partitions, encode twice in serial and parallel modes. Check deterministic frames, independent decode, typed row equality, key separation and exact payload receipts. |
| D01-A2 | D01-R2, R4 · resp-235, resp-270, resp-238 | Given an active v2 graph, run a no-op, a one-file edit and another build. Assert no first write, compatible cache hits, identical graph and ranked results to clean controls, and successful reopen through the supported interfaces. Cover mixed formats, schema change and Direct destinations. |
| D01-A3 | D01-R3, R4 · resp-108, resp-109, resp-232 | Inject malformed frames, oversized declarations, source changes, byte conflicts, short writes, disk exhaustion, cancellation and interrupted publication. Check miss versus fatal paths, reader safety, transient reload, retry and recovery against a clean result. |
| D01-A4 | D01-R2, R4 · resp-233, resp-234 | Hold a reader and live run across migration, then release each and run maintenance to completion twice. Compare retained keys, physical bytes and reasons. Require zero deletion of protected or ambiguous state and no second-pass collection of already retired entries. |
| D01-A5 | D01-R5 · resp-234 | Freeze identical source hashes, profiles and settings. Compare paired clean v2 and v3 builds on the same filesystem. Require the aggregate byte target and report resource costs, staging peaks, post-cleanup inventory and any incomplete measurement. |

## Validation and handoff

The current [writer](../../../src/artifact_store/envelope.rs) serializes pretty JSON. The [key derivation](../../../src/artifact_store/keys.rs) includes format version, [reuse](../../../src/artifact_store/publication/reuse.rs) compares exact bytes, and the [maintenance reader](../../../src/storage/maintenance/inspection/validation/artifact/envelope/fields.rs) requires v2. A writer-only switch would break compatibility. Include the [planner](../../../src/execution/parallel/build.rs), [reload](../../../src/execution/run/reload.rs) and [candidate checks](../../../src/api/materialization/validation/artifacts.rs) in the change review.

The proposed decision is lazy conversion on real builds, accepting temporary coexistence of protected formats. An eager rewrite would need extra space and separate recovery authority. Before implementation, resolve codec dependency, wire layout and supported downgrade details under an approved execution brief. Reconcile Scryer drift and any overlapping storage work against the actual implementation base. Attach revision-bound results for D01-A1–A5, native platform evidence and independent review before closure. No runtime criterion has been executed for v3.
