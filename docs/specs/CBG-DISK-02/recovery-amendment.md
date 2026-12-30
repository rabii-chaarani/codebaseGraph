# COD-149 · Interrupted Direct checkpoint · revision 0.3

[COD-149](https://linear.app/codebasegraph/issue/COD-149) ·
[CBG-DISK-02 R4 and A4](https://github.com/rabii-chaarani/codebaseGraph/blob/33a6c308a55501c51b46abe4ad1e56184419233d/docs/specs/CBG-DISK-02/spec.md)
· [Index selection](art-amendment.md). The maintainer retains closure.

A constrained first index worker left a rotated WAL on both main
39ecad3 (HASH) and the ART candidate. Direct preserved the active pair,
but the next independent build failed at schema open because the stale
checkpoint carried a different database ID. This prerequisite covers
an interrupted child with its writer still alive.

## Contract

Direct may discard only the current session's unpublished candidate
checkpoint, before ordinary abort cleanup. Require guarded absence at
admission, the same parent, live writer, empty phase registry, no
publication journal, reference mutation protection and a rooted recheck
of both file identities. Accept only regular single-link files with a
matching nonzero Ladybug 0.19.0 database ID. Keep native format checks
in the format owner. Validation alone grants no removal authority.

Preserve unbound, pre-existing, unsupported, swapped, linked and
journaled evidence. Never adopt residue from an earlier process by name.
Do not change live or published sidecars, lock files, reader behavior,
legacy cleanup or the publication protocol. Preserve the first error.
No automatic retry, recovery of orphaned parent runs or new user options.

## Evidence and limits

Exercise writer interruption before schema, node COPY, index and
connector COPY. With readers open, constrain the first index child,
check the original pair and results, then require a clean independent
retry at the same destination. Check negative ownership cases and
idempotence. Distinguish file-size limits from physical ENOSPC.
The broader low-space and platform gates remain in force.
