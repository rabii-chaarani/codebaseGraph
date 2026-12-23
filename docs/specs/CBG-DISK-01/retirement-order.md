# COD-148 · Managed retirement ordering · revision 0.2

[COD-148](https://linear.app/codebasegraph/issue/COD-148) ·
[D01-R4 and A4](https://github.com/rabii-chaarani/codebaseGraph/blob/2cc9cb5c6d6d6c66c1e96b9a69cd06b8c3179707/docs/specs/CBG-DISK-01/spec.md).
The maintainer retains closure. No new storage deletion authority.

On a637e906186dd06aa12621da8e2d72656fc5e5ed, across a real managed
v2 to v3 migration, release a staged run after observing the new active
pointer and keep an old reader through return. Both generation seals
were recorded. Ordinary maintenance retired the predecessor and all
run roots. The last 128 of 2,599 attempts each deferred with 36 entries
charged, no deletion and unchanged epoch 4083. A selected obsolete v2
key remained FrameReady. All 85 remaining phase roots required the
removed parent for their terminal proof. Canonical admission requires
an empty phase namespace. Both old keys remained (131,072 allocated
bytes). The active publication stayed unchanged.

## Ordering and boundaries

The coordinator owns the managed registry observation in the reference
domain, new root-removal selection in the terminal collector, related
new tests and this record. After ordinary receipt work and before
proposing a new managed run root removal, require the same managed
destination's external phase registry to be absent or provably empty.
Use rooted, no-follow reads bound to the captured destination. Stop on
the first entry. Defer on unsafe or unknown observations. Terminal
ownership already excludes creation of another legitimate child.

Keep phase cleanup eligible and preserve pending durable removal replay,
worker roots, Direct destinations, grants, cancellation, source identity,
all existing terminal guards and publication behavior. A residual phase
may delay unrelated managed run root removals in this domain. Never
adopt old orphaned phases or invent parent records. This prevents new
ordering failures. Existing stranded evidence still requires retention.

## Verification

Reproduce loss of parent eligibility with real scoped objects. Cover
empty, missing, populated and malformed registries, phase progress,
unrelated roles and interrupted removal replay. Repeat the paired
migration with a live reader and run, check protected identities before
release, use ordinary controller grants through retirement and check
a second pass. Record incomplete outcomes separately. Require independent
verification and adversarial review against main 39ecad3. No merge.
