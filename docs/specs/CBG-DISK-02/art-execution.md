# COD-149 · Compact primary indexes

[COD-149](https://linear.app/codebasegraph/issue/COD-149) ·
[Pinned CBG-DISK-02](https://github.com/rabii-chaarani/codebaseGraph/blob/33a6c308a55501c51b46abe4ad1e56184419233d/docs/specs/CBG-DISK-02/spec.md) ·
[Delegated decisions](art-approval.md) · [Prior experiment](execution.md)

The control is 5.2.0 at `39ecad3eea8b028c2578aea58c63df0eb49b6b33`.
Production snapshot `d5bd7f890d2c27c11e93e1f22700a68e0c011c59` includes
the Direct permission correction. Linux x86-64, debug build, Ladybug
0.19.0, unchanged parsing cache, scan coverage and spill settings.
The maintainer retains acceptance and closure.

## D02-A1 · R1 · resp-101

Repeat the [five-file control](execution.md) in Direct mode. Record
file length and st_blocks × 512 at each next phase request and after
close. The first successful ART trial gave these net increases in bytes.

| Phase | Count | HASH logical | HASH allocated | ART logical | ART allocated |
| --- | ---: | ---: | ---: | ---: | ---: |
| Schema | 1 | 356352 | 356352 | 356352 | 356352 |
| Node COPY | 23 | 6987776 | 6991872 | 6987776 | 6991872 |
| Index | 23 | 16994304 | 16994304 | 327680 | 327680 |
| Connector COPY and close | 45 | 2813952 | 2813952 | 0 | 0 |
| Closed database | | 27152384 | 27156480 | 7671808 | 7675904 |

Index creation dominated control growth. Connectors reused existing
space in the trial. The sample measures changes in file size including
checkpoints. It cannot assign internal pages, transient WAL or metadata
to individual rows. See the earlier synthetic fan-out, density and
repeated-string controls. Delaying relationship DDL regressed on a
smaller fixture, so this trial keeps the original schema timing.

## D02-A2 · R2 · resp-100/72

The staging writer identifies generated schemas. In src/db_writer,
write/schedule.rs retains HASH for repeated targets, while statements.rs
and the phase executors share the physical choice for single-input
generated tables. Public low-level and custom schema requests retain
HASH. Native plans and catalog definitions expose the difference.
storage/maintenance/inspection/native_projection checks the index
identity, table, string id property and metadata agreement. Recognition
does not confer cleanup authority. Tests in write/art_tests.rs and
native_projection/index_tests.rs include mixed kinds and malformed
metadata. A remapped primary property reproduced a false acceptance
before the catalog check was tightened.

Independent verification of the index trial reopened the databases and
matched 280 native cases covering fields, ordered syntax and endpoints.
It checked 23 catalog definitions, 46 primary-key and scan plans,
83 hit/miss pairs, 45 range cases and 23 CLI cases including errors,
parameters and layer selection. Reading a HASH graph with the new
binary preserved its bytes. Managed checks compared six search files
and ten ordered JSON responses per stage, including empty searches.

## D02-A3 · R2–R4 · resp-101/274

Initial Direct ART trials allocated 7,675,904 and 7,671,808 bytes for
the database. The larger saved 19,480,576 bytes across both the DB
(71.73%) and bundle (71.72%) against the smallest of three controls.
The first managed cold build with search saved 1,150,976 bytes against
7,491,584 allocated for the control bundle. These trials preceded the
Direct abort correction. Two other Direct trials and one managed edit
failed during guarded worker startup and supplied no completed size.
Two further Direct trials during recovery development failed at startup.

Initial sampled coordinator-plus-worker memory fell from 188–189 MB
to 105–108 MB (Linux PSS with a VmRSS fallback). Build times
overlapped under shared load. One bounded inclusive syntax range median
rose from 11.629 to 17.871 ms in the first two pairs. The median over
all three controls was 12.146 ms. Do not infer a general speedup.
Neither Linux fixture establishes reference-scale savings on the
specified Mac repository. Platform qualification remains open.

## D02-A4 · R4 · resp-108/109/232

At the first index child, a 4,096-byte RLIMIT_FSIZE reproduced a rotated
checkpoint that blocked the next build on both HASH and ART. The live
Direct session now pins a fresh candidate before isolated schema creation.
After either schema outcome, the writer rechecks the creation pin.
Retention alone cannot authorize removal. On abort the session
checks the writer, parent, empty registry, absent publication journal,
candidate identity and matching native checkpoint under mutation
protection. The native header reader provides facts only. Preserve
unknown, replaced, linked, unbound and journaled evidence. Do not adopt
an orphan after parent death. See storage/direct/session/checkpoint and
api/materialization/storage/checkpoint_tests.

On the production snapshot, hold a reader over a published Direct graph,
edit the fixture and withhold the debug worker barrier independently at
schema, node COPY, ART index and connector COPY. Then limit the first
index child as above. All five failures preserved the active database
and manifest hashes and original results for held and fresh readers.
The limited child died with SIGXFSZ. A separate unrestricted build at
the same destination published the edit and reopened successfully.
This does not simulate physical ENOSPC or complete stale-base testing.

The first reservation used 0600 where native creation used 0644.
The corrected rooted creation requests 0644 subject to the process
umask. Child regressions passed under 0022, 0027 and 0077. The
independent adversarial reviewer (gpt-6.2-sol, max) verified the
property, abort and permission fixes. The independent performance and
correctness verifier used gpt-6.2-sol at high effort.

In a separate Linux fault run, interpose write, pwrite and pwrite64
only for the first index child and unpublished candidate path in a
scratch repository. Return ENOSPC once. The 578-byte WAL write at
offset zero failed with the original OS diagnostic. Both readers and
published hashes remained unchanged. With interposition removed, an
independent build published and reopened the edit. This was injected
I/O failure on one file, not exhaustion of the host filesystem.
The storage foundation suite passed 309 tests including rejection of
a stale managed base. One existing test was ignored.

## Final Direct replicates and quality checks

The final binary completed 92 requests per run. The verifier matched
input hashes, modes and the complete D02-A2 Direct comparison above
for **each** candidate. All controls occupied 27,156,480 DB bytes and
27,160,576 bundle bytes. Every candidate occupied 7,671,808 DB bytes
and 7,675,904 bundle bytes. The largest candidate beat the smallest
control by 19,484,672 bytes (71.75% DB, 71.74% bundle). Peak sampled
and retained state dropped from 43,159,552 to 23,674,880 bytes.

| Run | Wall s | Top process RSS KiB | Sampled DB phase memory bytes |
| --- | ---: | ---: | ---: |
| HASH b1 | 324.081 | 212632 | 187588608 |
| HASH b2 | 618.054 | 214424 | 188906496 |
| HASH b4 | 364.877 | 214164 | 189125632 |
| ART ok1 | 294.849 | 110908 | 111520768 |
| ART ok2 | 135.132 | 111052 | 108020736 |
| ART ok3 | 152.619 | 109048 | 109950976 |

Reopen the matched archived HASH graph alongside each ART database.
Median reopen fell from 718.613 to 546.264 ms and raw query time rose
from 9.063 to 9.333 ms. With nine observations per kind, the inclusive
syntax range median fell from 6.209 to 6.030 ms and mixed descending
LIMIT rose from 6.241 to 10.622 ms. These are small shared-host samples.

At `48169a95d6eddbafaba2407a400b73840a57bc65`, the reviewed test
helper extraction retained 118 passing and two ignored tests. Run
`cargo test --workspace --lib --locked -- storage::locks::tests::rooted_directory storage::checkpoint_tests db_writer:: staging_writer:: storage::maintenance::inspection::native_projection::`.
Formatting, `ast-metrics lint .` (zero violations) and workspace Clippy
with all targets and features denying warnings, dead code, unused imports
and unreachable code passed. Repository `jscpd --gitignore` found the
same 70 file-pair and fragment matches as main (2,910 lines).

## Schema checkpoint retry · D02-A4

On 58218356dc94ba9bcd87bcc0aecc818010781368 an injected ENOSPC
at the first explicit schema checkpoint left the unpublished candidate
and its rotated WAL. The next Direct session could not start. This
reproduced the [COD-151 interruption](https://github.com/rabii-chaarani/codebaseGraph/blob/d2d0d295db1f0e99a68ad8fbf1032c0d6330cdf4/docs/specs/CBG-DISK-04/checkpoint.md).

The engineering decisions agent approved the same bounded refinement
to [revision 0.3](recovery-amendment.md) for COD-149. Recheck and retain
the original exclusive creation pin on either schema result. Preserve
the original phase error. Keep storage validation, reference mutation,
journal and ownership checks unchanged. No adoption of residue.

The coordinator owns the schema reservation wrapper, test-only export,
reservation documentation and new storage regression from COD-151.
Require initialized, unstarted and substituted file cases and a real
schema CHECKPOINT write failure with a held reader and independent retry.
No change to the ART schedule, output format or reference workload.

On Linux x86-64 at 186ff111faaff415ba4c94845129e72a57207d6a the
debug CLI SHA-256 was
`b82b27e809ceed503cb50ba30021c44f6dc9bd26eb9abca808393c48a47c707b`.
Build a one-function Direct root in serial full mode without search or
Git. Hold a native reader and edit the function. At the schema barrier,
fail the first write to the unpublished database with a rotated
checkpoint present. The 4,096-byte write at offset 4,096 returned ENOSPC.
The error retained the explicit CHECKPOINT context. Abort left no
candidate paths. Both published hashes and held and reopened function
rows stayed unchanged. A clean independent retry at the same destination
published the edit. This injects one write failure and assumes cleanup
I/O remains available. It does not simulate a full physical volume.

The focused command above with `api::boundary_tests::` added passed
127 tests with two existing ignores, including the three interruption
cases. Formatting, strict Clippy and AST lint passed. The earlier
allocation and latency table belongs to the original ART experiment.
