# COD-149 writer experiment

[Linear](https://linear.app/codebasegraph/issue/COD-149) ·
[CBG-DISK-02 revision 0.1](https://github.com/rabii-chaarani/codebaseGraph/blob/33a6c308a55501c51b46abe4ad1e56184419233d/docs/specs/CBG-DISK-02/spec.md) ·
[Backlog approval](https://github.com/rabii-chaarani/codebaseGraph/blob/c4cd86a53b0421393e946ce20ff3760e626722b5/docs/specs/CBG-DISK-02/approval.md)

Baseline 5.2.0 at 39ecad3eea8b028c2578aea58c63df0eb49b6b33, unchanged v2 cache,
parser coverage and rebuild policy. The maintainer requested implementation
and delegated technical decisions to the engineering decisions agent. That
agent approved a bounded candidate after the D02-A1 profile below. The
coordinator owns implementation. Independent review and verification precede
handoff. Platform qualification and closure remain separate. Scryer and wiki
are unavailable and the maintainer directed work to proceed.

## D02-A1 · R1 · resp-101

A cold Direct build of five frozen Rust and Python files ran 68 sequential
COPYs. Size observations at the next guarded phase include the preceding
checkpoint and worker close. The final sample follows publication. Deltas
include file reuse and internal catalog work. They do not isolate table sizes.

| Boundary | Cumulative logical bytes | Allocated bytes |
| --- | ---: | ---: |
| Initial schema | 356,352 | 356,352 |
| 23 node and relation-row loads | 7,344,128 | 7,348,224 |
| 23 primary-key indexes | 24,338,432 | 24,342,528 |
| 45 endpoint loads and close | 27,152,384 | 27,156,480 |

The index interval accounts for 16,994,304 bytes of net growth. Statement
replay with guarded opens and one thread reduced final allocation by 212,992
bytes when the 50 generated relationship definitions moved just before the
first endpoint load. Moving them before the deferred indexes saved nothing.
The same later placement reduced synthetic syntax graphs by 57,344–61,440
bytes across 128 and 4,096 captures, fan-out 2 and 64 and unique or repeated
192-byte text. Summary, text, metadata and endpoints are queryable. Removing
them is outside the contract. Five zero pages in the initial sample do not
justify platform-specific sparse file manipulation.

## Execution and gates

- **D02-A2, R2, resp-100/72** Only the generated schema path in
  src/staging_writer/writer.rs opts in. The db_writer owner in mod.rs,
  write.rs and write/{direct,load,deferred,isolate,schema,relations}.rs
  retains every definition and all COPY, repeated-table index and FTS order.
  Use one existing isolated Schema phase for deferred definitions and the
  existing connection in fallback. No new public request, engine, schema,
  memory limit or reader behavior. Compare reopened fields, IDs, order,
  traversal, lookups and searches. No late phase when no connectors load.
- **D02-A3, R2–R4, resp-101/274** Require largest candidate smaller than
  smallest control for both closed DB and whole generation in three matched
  builds. Include companions, time, memory and peak allocation. The Linux
  fixture is diagnostic. Reference and native platform gates stay open.
- **D02-A4, R4, resp-108/109/232** Add writer tests for order and failure.
  Return the first error, with no replay, and preserve prior publication.
  Check low space, cancellation, stale bases, active readers and clean retry.
  Preserve CBG-COPY-01 limits. Reject a failed experiment.
