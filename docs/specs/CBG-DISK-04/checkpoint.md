# COD-151 · Direct retry prerequisite

[COD-151](https://linear.app/codebasegraph/issue/COD-151) D04-R4/A4 at
[d0f29e88](https://github.com/rabii-chaarani/codebaseGraph/blob/d0f29e88887cbed0cf71bb77291e6cb3c5e5439b/docs/specs/CBG-DISK-04/spec.md).
On 67e1cd54cfe062b647ee0badb6ceda0256e84821 the second COPY failed
with injected ENOSPC on the unpublished database at offset 102400.
Both readers returned the original graph and the active pair stayed
byte-identical. An 88-byte rotated checkpoint survived abort and the
independent retry failed at schema open with a database ID mismatch.

The engineering decisions agent approved reusing only the
[Direct checkpoint contract](https://github.com/rabii-chaarani/codebaseGraph/blob/cb782ec85a9e616f593cca367d0494648a10d3ff/docs/specs/CBG-DISK-02/recovery-amendment.md)
from COD-149 tree 58218356dc94ba9bcd87bcc0aecc818010781368 in #804.
Keep this prerequisite identical across branches, including the Unix
creation mode and negative ownership tests. Preserve the HASH schedule,
advisory, COPY callbacks, existing tests and publication protocol.

The coordinator owns Direct session reservation, phase scope, abort
cleanup, rooted handle creation, native checkpoint identity checks and
new checkpoint tests from that tree. Require the same registered parent
and candidate, guarded absence before creation, quiescence, no publication
journal and matching native database ID. Never adopt orphaned checkpoints.
Reproduce on a fresh destination with an old reader, verify failed input
retention, active hashes, independent retry and negative identity cases.
Keep the original failed fixture. Independent verification and review
remain required. No release or merge authority.
