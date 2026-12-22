# CBG-DISK-02 · Reduce the disk footprint of the queryable graph

| Proposal | Revision 0.1 · 22 December 2026 |
| --- | --- |
| Canonical path | `docs/specs/CBG-DISK-02/spec.md` |
| Source baseline | [main at 39ecad3e](https://github.com/rabii-chaarani/codebaseGraph/tree/39ecad3eea8b028c2578aea58c63df0eb49b6b33) · 5.2.0 |
| Authority | Scryer documentation change `chg-6bnpdz` · Graph Writer `node-81`, Graph Store `node-88`, Materialization API `node-56` |
| Decision and closure | Repository maintainer. Proposal only. Record the Linear link, exact revision and human decision separately. Implementation, qualification and closure remain open. |

## Outcome and evidence

Developers need smaller ready-to-query graphs with the same coverage, identifiers and query results. In the observed Mac generation `82507-1797888710626746000-1`, the database alone used 10,291,892,224 bytes. Search files added 329,069,632 bytes. The 8,017,817 physical node rows included 1,640,857 syntax captures and 1,590,134 syntax-child relations. Row counts do not establish each table's byte share.

An offline round trip of independent 64 KiB blocks yielded 1,169,459,608 compressed bytes. That experiment omitted the structures and work required to operate a database. The 4–6 GiB whole-store estimate from the study remains exploratory. Success is measured on reopened, usable generations.

## Contract

Retain [materialization](../../../knowledge/architecture/materialization-pipeline.md), [storage lifecycle](../../../knowledge/architecture/graph-storage-lifecycle.md) and [COPY failure handling](../CBG-COPY-01/spec.md). Preserve managed and Direct destinations. No change to scan coverage, parsing cache, query language, public schema, engine dependency, activation, recovery or search features. Treat the cache, parser exclusion and peak-workspace proposals as separate experiments.

| Requirement | Observable behaviour |
| --- | --- |
| D02-R1 | Profile the current writer on a frozen repository and synthetic graphs varying syntax density, relation fan-out and repeated text. Attribute growth to schema, node and relation loads, primary-key indexes, connectors and final checkpoints where measurable. Distinguish measured deltas, estimates and unattributed space. |
| D02-R2 | Use the profile to select the smallest compatible change to stored representation or loading. Examine repeated strings and metadata, syntax rows and endpoint storage. Preserve all externally queryable fields, ordered syntax relationships, stable IDs, connector traversal, primary-key lookups, search ranking and deterministic output. |
| D02-R3 | Compare fully closed and reopened generations in at least three paired builds on the same host, filesystem, source hashes, profiles, engine and settings. Require the largest candidate allocation to be smaller than the smallest control allocation for both the database and complete generation. Measure all required companion files and account for any relocated bytes. |
| D02-R4 | Keep existing generations readable without conversion on open. Use fresh candidates, existing guarded database access, sequential COPY, required index ordering and atomic publication. Report build time, peak disk, peak memory, reopen latency and representative query latency. Escalate material trade-offs before selecting a change. |

## Failure and recovery

Discard an unsuccessful experiment. If no compatible option clears the size and parity checks, retain the baseline and report the measured constraint. A schema or engine change requires a separate approved revision. On cancellation, failed COPY, index, checkpoint, validation or out-of-space failure, stop mutating the candidate and surface the primary error. Preserve the previous graph and all leases. Recover through the existing journal and retry with a fresh candidate.

## Acceptance and verification

| Criterion | Requirement and Scryer claim | Given / when / then and method |
| --- | --- | --- |
| D02-A1 | D02-R1 · resp-101 | Given identical inputs, profile the baseline and explain material byte growth by phase. Record logical and allocated bytes separately and reconcile the final total. Explicitly report unavailable measurements. |
| D02-A2 | D02-R2 · resp-100, resp-72 | Given matching control and candidate graphs, compare canonical rows, fields, endpoints, ordered child positions and ID lookups after reopen. Exercise semantic, syntax and hybrid search, query and context, including ties, empty results and invalid inputs across supported interfaces. |
| D02-A3 | D02-R2, R3, R4 · resp-101, resp-274 | Given paired full builds and an identical edit sequence, verify repeatable size reduction on the reference repository, complete-generation parity and valid search sidecars. Report each run, absolute and percentage savings and latency distributions. Hold all other optimisations fixed. |
| D02-A4 | D02-R4 · resp-108, resp-109, resp-232 | With readers on the previous graph, interrupt each write phase and test low-space and stale-base failures. Check old and new reader results, unchanged prior publication, Direct pair recovery and clean retry. |

## Validation and handoff

The [writer](../../../src/staging_writer/rows.rs) populates both text and summary. The [connector pass](../../../src/staging_writer/accumulator/finish/connections.rs) represents both endpoints. The [load schedule](../../../src/db_writer/write/schedule.rs) and [repeated-table index rule](../../../src/db_writer/write/nodes.rs) constrain changes. The [reopen check](../../../src/api/materialization/validation/graph.rs) compares counts and search integrity. It cannot by itself prove identical property or endpoint results. [Generation sizing](../../../src/storage/managed/generation/metadata/sizes.rs) includes companion files.

Validate the measurement and parity contract now. Decide the physical change after profiling, with source ownership, compatibility and performance limits in an approved execution brief. If preserving raw query results rules out a design, return it to the maintainer. Require platform evidence and independent review of D02-A1–A4 before closure. No alternative writer has been implemented or qualified.
