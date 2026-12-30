# COD-157 · R5/A5 · Offline structural reads

Revision 1, coordinator owned, proposed against staging 8b5f2dbe0ea31dffaef352375f91fccef5636283.
[Issue](https://linear.app/codebasegraph/issue/COD-157) · [Spec](spec.md) · [Architecture](execution.md).
D04 landed in #817. Maintainer directs one reviewed staging PR and hosted CI
at main promotion. Preserve dev, tests, legacy paths, live stores and releases.

Add Rust read primitives in the Graph Read Service over a borrowed D04 snapshot.
Storage supplies the indexed tree key and language by canonical path without
exposing its inventory. No source or database reads, query execution, writes,
new dependencies, transport changes or semantic inference. D07 owns cutover.

- A5 search combines optional case-sensitive literal keyword on stored leaf
  previews, exact label (the stored preview), exact grammar kind and exact
  canonical repository-relative file path. Require at least one nonblank
  filter. Preserve literal whitespace. Use the kind index when selected.
  Order exact keyword matches, prefixes, substrings, then path and preorder.
  With no keyword, use path and preorder. A missing search path has no hits.
- A5 identity is path, D03 tree key and preorder ordinal. Return language,
  grammar kind, field, preview, one-based rows, half-open byte span, named
  child count and syntax flags. Reject stale or invalid targets even on
  leaf or root navigation. Unrelated edits preserve valid IDs.
- A5 context selects self, immediate parent, ordered named children,
  siblings excluding self in document order or nearest-first ancestors.
  Enclosing by file and byte returns the deepest named containing node.
  Empty spans enclose no byte. EOF returns none, past EOF fails.
- Search and context limits are 1 through 1000 with explicit truncation
  only on an extra match. Bound retained hits. Propagate selected read
  errors even beyond the result limit. D07 owns transport budgets.

Coordinator writes this file, offline-approval.md in this directory,
src/api/{mod,graph_read}.rs, src/api/graph_read/offline/{mod,search,context,tests}.rs
and src/storage/syntax/{mod,inventory}.rs only. Verify by TDD against a direct
walk, disconnected source, duplicates, Unicode, missing tokens, malformed
input, limits, stale targets, retained snapshots and corrupt storage. Require
focused tests, strict workspace Clippy, formatting, duplication checks and
independent correctness, performance, final and adversarial reviews. Retain
unfiltered metrics. Require no new method findings. Permit only reviewed
file aggregates for these cohesive modules (complexity, maintainability,
registration coupling and test length), with explicit per-file rationale.
Record evidence on PR and Linear. Reconcile full suite before main.
