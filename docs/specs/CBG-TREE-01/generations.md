# COD-156 · R4/A4 · Immutable syntax generations

Revision 1, coordinator owned, proposed against staging ef88173681ad139dba1239e2a2588f009c5cb58a.
[Issue](https://linear.app/codebasegraph/issue/COD-156) · [Contract](spec.md) · [Architecture](execution.md).
Maintainer routing supersedes the historical base. One reviewed PR to staging,
hosted CI at main promotion. Preserve dev, existing tests and all deployment paths.

D03 is integrated. The execution owner accepts a complete snapshot supplied
under an exclusive writer lease for a caller-authorized, stable, isolated
directory. The caller owns confinement, lifetime of that directory, source
selection and trusted compiled grammar fingerprints per D03. Reject duplicate
or noncanonical paths. Storage binds sorted file and kind indexes, normalized
parser settings, hashes and one verified D03 receipt per distinct key in an
immutable inventory. Publish a bounded active reference atomically last.
Reuse verified active trees across renames and duplicates without parsing.
Readers pin an immutable inventory and retain access to its trees. No cleanup
in this slice. Preserve conflicting bytes, recover damaged objects under new
names on authorized refresh, reject malformed control files without replacement.
No migration, live integration, source persistence, dependencies or legacy changes.
D07/D08 own live snapshot admission, freshness and migration.

Coordinator writes only this file, generations-approval.md in this directory,
src/api/mod.rs, src/execution/{mod,syntax}.rs, src/storage/mod.rs,
src/storage/syntax/{mod,files,inventory,tests}.rs and src/tree_codec/{mod,frame}.rs
for the shared size bound. Expose staged Rust snapshot and refresh primitives.
A4 tests in storage compare clean and incremental generations for edits,
deletes, renames, duplicate input, grammar drift and racing writers, count
parses and publications, hold readers and exercise invalid paths, corruption
and failed publication. Run baseline, red/green focused tests, formatting,
strict Clippy, independent correctness and reuse measurements, fresh final
and adversarial review. Record evidence on the PR and Linear. Reconcile the
full local suite before promotion, including legacy fixture environment.

## Revision 1.1 · A4 local metrics disposition proposal

For COD-156 only, retain the full AST report and identify findings against
staging by changed path. Require no new method complexity or length findings.
Review aggregate file complexity, maintainability and test-only file length
independently for cohesion and correctness. Accept only those aggregate
categories with documented reasoning and Engineering Decisions approval.
No tooling, baselines, CI or duplication changes. Use sorted file ordinals
in kind postings and verify index bounds. Include recovery when a missing
frame is rebuilt to identical bytes and a failed build after staging a tree.

## Revision 1.2 · Aggregate test coverage and module registration

Extend revision 1.1 only to the aggregate complexity of syntax/tests.rs
covering the additional failure and index scenarios, and the eleventh
outgoing dependency reported on storage/mod.rs for registering syntax
alongside legacy modules pending D09. Preserve the storage boundary.
Compare unchanged D03 file metrics on tree_codec/mod.rs and frame.rs against
the codec report (maintainability 64 and aggregate complexity 28).
Allow only the shared constant visibility change there. Keep the method,
independent review, evidence and delivery constraints of revision 1.1.
