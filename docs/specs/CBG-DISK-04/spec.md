# CBG-DISK-04 · Reduce peak disk space during graph rebuilds

| Proposal | Revision 0.1 · 22 December 2026 |
| --- | --- |
| Canonical path | `docs/specs/CBG-DISK-04/spec.md` |
| Source baseline | [main at 39ecad3e](https://github.com/rabii-chaarani/codebaseGraph/tree/39ecad3eea8b028c2578aea58c63df0eb49b6b33) · 5.2.0 |
| Authority | Scryer documentation change `chg-6bnpdz` · Materialization API `node-56`, Graph Writer `node-81`, Graph Store `node-88` |
| Decision and closure | Repository maintainer. Proposal only. Record the Linear link, exact revision and human decision separately. Implementation, qualification and closure remain open. |

## Outcome and evidence

Keep the published graph available during rebuilds, lower the maximum space occupied at one time and warn when free space looks inadequate. In the original study the active generation alone occupied 9.89 GiB while free space reached 8.51 GiB. The cost of staging on top of a replacement generation was unmeasured. Free space changes over time.

Preserve [storage recovery](../../../knowledge/architecture/graph-storage-lifecycle.md), [refresh](../../../knowledge/architecture/graph-freshness-recovery.md), [disk cleanup](../../../knowledge/architecture/graph-disk-cleanup-contract.md) DC-S3-R1–R3/R7–R8 and [CBG-COPY-01 RM1–RM5](../CBG-COPY-01/resource-ceilings-amendment.md). Keep the active dataset, database format, source coverage and persistent cache encoding fixed for comparison. No new quota, hard workload cutoff, automatic deletion policy or public configuration option.

## Contract

| Requirement | Observable behaviour |
| --- | --- |
| D04-R1 | Measure allocated bytes over time from before run creation through publication, recovery and retirement. Distinguish active and leased generations, existing and newly written cache entries, snapshots, private sort runs, COPY inputs, search scratch, candidate, journals and engine spill. Count a physical file once per observation. Report the maximum simultaneous total and increase over the starting footprint, by volume and across the run. |
| D04-R2 | Before substantial staging, check space available to the current process on the actual destination and scratch volumes. Compare known free bytes with the previous complete output on the same volume and any separately justified estimate of concurrent temporary demand. If below the estimate, issue an advisory with available bytes, basis and affected phase through existing diagnostics. Treat missing history or unavailable estimates as unknown. Preserve plan-only and no-change behaviour. |
| D04-R3 | Reduce the measured peak by streaming compression of private merge runs or shortening their lifetime after proven final consumption. Profile both before choosing. Preserve deterministic merge order, oversize-record handling, chunk rotation, bounded queues, sequential COPY, early indexes and search inputs. Never discard a file needed for a later reader, retry, verification or recovery. |
| D04-R4 | Preserve atomic generation replacement, active readers, Direct destination recovery, ownership and containment. Keep pressure diagnostics distinct from actual write failures. No optimistic credit for future cleanup. Never remove active graph or cache state to make a candidate fit. |
| D04-R5 | On the frozen reference rebuild, the largest additional peak across at least three candidate runs must be below the smallest matched control peak. Also require a smaller absolute peak for equal initial state. Report cold-build and incremental results, build duration, memory, bytes written, retained bytes and any regressions separately. |

## Failure and recovery

A space estimate is advisory. It must neither reject a feasible build nor promise success. Unknown capacity and arithmetic overflow must not be shown as zero or silently treated as sufficient. If space disappears mid-run, surface the first real error and phase, preserve working readers and prevent partial activation. Abort or reconcile according to the publication point. Preserve ambiguous ownership and pending edits. Retry from a fresh candidate when the existing retry policy permits. Report deferred cleanup separately.

## Acceptance and verification

| Criterion | Requirement and Scryer claim | Given / when / then and method |
| --- | --- | --- |
| D04-A1 | D04-R1, R5 · resp-231, resp-273 | Given paired isolated builds with matching initial inventories, observe allocation at file lifetime and phase boundaries. Record filesystem, sampling gaps and per-volume physical identities. Compare peaks at common instants. An incomplete lower bound alone cannot establish a reduction. |
| D04-A2 | D04-R2 · resp-71, resp-270 | Inject less, equal, more and unknown free space, a missing prior generation, separate volumes and a shrinking input. Check advisory behaviour, unchanged build eligibility, equivalent diagnostics on affected surfaces and no extra write for plans or idle refresh. |
| D04-A3 | D04-R3, R5 · resp-100, resp-273, resp-238 | Exercise many merge levels, oversized records, repeated COPY targets, serial and parallel parsing, search enabled and disabled. Compare IDs, edges, ordering, primary-key reads, ranked results and reopened graph against controls. Verify scratch files survive until their final consumer. |
| D04-A4 | D04-R4 · resp-108, resp-109, resp-232, resp-233 | Inject disk exhaustion and cancellation during merge, search, COPY, checkpoint and publication in isolated fixtures. Hold an old reader, kill a worker, restart and retry. Require a coherent old or fully committed new graph, preserved evidence and eventual authorised cleanup. |

## Validation and handoff

The existing [spill counter](../../../src/staging_writer/spill/accounting.rs) totals writes. [Phase high-water marks](../../../src/execution/run/summary.rs) track memory. Neither measures the simultaneous disk peak. [Execution binding](../../../src/api/materialization/execution/bind.rs) resolves paths. [Search and database output](../../../src/execution/run/output.rs) both consume staging. [Stream cleanup](../../../src/staging_writer/spill/cleanup.rs) already retires some inputs. The existing [publication preflight](../../../src/api/materialization/publication/preflight.rs) validates a completed candidate, too late for an early space warning.

Validate the advisory policy and matched peak test now. The later execution brief must specify the estimator, selected scratch changes, diagnostic delivery and ownership after profiling. Reuse an approved codec if available. No dependency on a cache migration or source exclusion. Require isolated fault injection, applicable native platform evidence and independent review of D04-A1–A4 before closure. No live rebuild or low-space fault was attempted.
