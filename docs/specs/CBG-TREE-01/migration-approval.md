# COD-160 D08 decision

The maintainer directed staged PRs with hosted CI required for main and
delegated technical decisions to Engineering Decisions. Under that delegation
engineering_decisions_d08 approved R8/A8 only as specified in
[migration.md](https://github.com/rabii-chaarani/codebaseGraph/blob/5ecf8a57823f3944d9801c0fe2bbb15793490d1d/docs/specs/CBG-TREE-01/migration.md)
at 5ecf8a57823f3944d9801c0fe2bbb15793490d1d over e9a847a4c535dfcc0af5f4a63e0b3551c16166b3.
[Decision reference](https://linear.app/codebasegraph/issue/COD-160#comment-3c1ddad7-90cc-4ed5-a3de-f0c4bc589ba1).
Coordinator may additionally edit src/api/{mod,refresh}.rs, src/api/facade/owner.rs,
src/materialization_worker.rs and src/storage/managed/write/admission/ownership.rs
for module wiring, authorized startup/watch, worker isolation and existing
writer/recovery authority. CLI owner remains materialization/mod.rs and submodules.
Preserve all verification gates. Only explicit isolated regression processes
may use the temporary v5 switch. Remove it in D09 before promotion.
No live activation, legacy retirement or release.

After review of 5a32a88856b0fb0d85f3b1fb1a117913120826f0,
engineering_decisions_d08 additionally authorized the coordinator to bypass
v5 maintenance startup in src/coordinator/owner/worker.rs only in syntax
mode, preserving refresh, dispatch, cancellation, shutdown and owner leases.
Use existing ManagedStore::resolve_active_read to validate the ready legacy
base. No change to R8/A8, approval revision or delivery gates.
