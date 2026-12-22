# COD-149 · Draft experiment authorization

The maintainer requested another approach to COD-149 in this thread's
follow-up goal and delegated technical approval to the engineering
decisions agent. That agent reviewed and approved the exact
[revision 0.2 amendment](https://github.com/rabii-chaarani/codebaseGraph/blob/a9f84424a79da689dbf083ad1a9548434a5af331/docs/specs/CBG-DISK-02/art-amendment.md)
at `a9f84424a79da689dbf083ad1a9548434a5af331`.

Scope is implementation and verification in [PR 802](https://github.com/rabii-chaarani/codebaseGraph/pull/802)
of private generated single-COPY string primary indexes and read-only
native observation. Custom schema and public low-level writer paths retain
their existing choices. D02-A1–A4 remain open pending evidence. The
decision grants no merge, release or closure authority.

The same delegated engineering decisions agent reviewed and signed off
[recovery revision 0.3](https://github.com/rabii-chaarani/codebaseGraph/blob/cb782ec85a9e616f593cca367d0494648a10d3ff/docs/specs/CBG-DISK-02/recovery-amendment.md)
at `cb782ec85a9e616f593cca367d0494648a10d3ff`. This covers D02-A4
live-parent abort cleanup only, after identical HASH and ART first-index
file-size faults blocked the next independent build. Direct owns the
absence and identity checks. Native header validation over pinned handles
supplies facts only. Preserve the checkpoint and its associated evidence
if any check fails. Parent-death adoption remains excluded.
