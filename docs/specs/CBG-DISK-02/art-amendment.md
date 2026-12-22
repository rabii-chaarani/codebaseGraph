# COD-149 · Physical index selection · revision 0.2

This draft amendment supplements [CBG-DISK-02 revision 0.1](https://github.com/rabii-chaarani/codebaseGraph/blob/33a6c308a55501c51b46abe4ad1e56184419233d/docs/specs/CBG-DISK-02/spec.md)
and [COD-149](https://linear.app/codebasegraph/issue/COD-149). The maintainer
owns closure. The previous rejected DDL timing experiment stays rejected.

## D02-R2 and R4

The graph writer may select Ladybug 0.19.0's built-in adaptive radix tree
(ART) for the string id primary key on a fresh, product-generated node
table with exactly one COPY input. Keep the name pk_&lt;table&gt;_id.
The physical index type and definition are visible in native catalog
metadata. Preserve the public graph schema and every supported graph
query. Preserve HASH on repeated targets, caller-defined schemas and
public low-level writer requests. Never convert a generation on open.

The staging owner conveys whether it generated the schema. The existing
schedule owns repeated-target detection and index timing. Isolated and
in-process execution share statement generation. Preserve first-chunk
HASH creation for repeated tables, COPY and index checkpoints, guarded
open, first-error reporting and no replay. No new engine or options.

Read-only maintenance may recognize exact ART and HASH kinds within
the existing native projection. Preserve name, alias, relationship to
the table and primary property, bounded opaque storage and fail-closed
handling. Recognition grants no authority to delete anything. Preserve
unknown and conflicting evidence.

## Verification and disposition

D02-A1–A4 remain required. Compare closed database and complete generation
allocation against main 39ecad3 with identical inputs. Check primary-key
plans and results, ordered syntax and connectors, search and context,
mixed index kinds, older HASH generations, invalid metadata and recovery.
Reject any incompatible design. Keep this work in draft until verified
on the reference repository and required platforms. No merge or release.
