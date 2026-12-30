# COD-158 · R6/A6 · Native Tree-sitter patterns

Revision 1 proposed against staging d47495bb927263759866a187f7383725b02d0f57.
[Issue](https://linear.app/codebasegraph/issue/COD-158) · [Contract](spec.md) · [Architecture](execution.md).
D04 and D05 integrated. Maintainer directs reviewed staging merges and
hosted CI for promotion to main. Preserve dev, existing tests and live stores.

Add a Rust read session borrowing a pinned snapshot, with caller-authorized
stable source root, caller-supplied exact compiled grammar fingerprint,
canonical grammar language, native query and optional exact indexed path.
The caller owns root authority and fingerprint as in D03. D07 owns transports.
No live cutover, second database, native pointer persistence, migration,
new dependency, deployment or release.

- Scanner reads only indexed relative components below the retained root
  via no-follow handles. Add a separate UTF-8 read-only path to rooted
  operations without widening fixed-control names. Reject nonregular files,
  links and unsafe components. Hash the exact parser/predicate input and
  repeat the confined source check before returning. Use pinned D04 key,
  grammar and source receipts, recheck the projected ordinal against D04
  on capture. Never use stale cached source. Report unavailable, changed
  and incompatible files explicitly as incomplete and discard their matches.
  An absent requested path is unavailable. Other grammar files are excluded.
- The parser owns native compilation, text predicates and execution. Reject
  invalid queries and unsupported properties/directives with locations.
  Preserve repeated captures, native order, anonymous spans without IDs and
  D05 IDs for retained named nodes. Include native child counts and fields.
  Never prune by kind. Sort by path, min capture start, max capture end,
  pattern, native sequence. Captureless matches have empty captures and
  a zero ordering span. Limit 1..1000 grouped matches, report truncation
  only on extra results. Mark native cursor overflow incomplete. Fail closed
  on cancellation, elapsed deadline or resource errors. Poll during source
  reads, parsing, traversal and cursor work. Bound patterns to 4096 UTF-8
  bytes, source to 64 MiB/file, retained captures to 65536 per request.
- Charge the session LRU conservatively by source bytes, per-tree overhead
  and native descendant count (Tree-sitter exposes no allocator size). Report
  estimated retained bytes, hits and evictions. Partition by pinned generation
  and D03 grammar-bound key. Bypass oversized entries and zero budget.
- Compare with direct QueryCursor on predicates, fields, grouping, aliases,
  malformed patterns, anonymous and repeated captures, bounds, cache behavior,
  missing/changed/unreadable files, races, cancellation and deadlines.
  Keep red/green, formatting, strict workspace Clippy, duplication checks,
  independent performance/correctness and final/adversarial review evidence
  on Linear and PR. Retain unfiltered AST reports. Require zero new method
  findings. Permit only independently reviewed file aggregates (complexity,
  maintainability, coupling and test length), with per-file rationale.
  Reconcile full suite and platform qualification before main.

Coordinator writes only this file and native-approval.md in this directory,
src/api/{mod,graph_read}.rs, src/api/graph_read/native/{mod,execute,results,tests}.rs,
src/parser/tree_sitter.rs, src/parser/tree_sitter/pattern/{mod,cache,cursor,projection,tests}.rs,
src/scan.rs, src/scan/confined.rs, src/storage/syntax/mod.rs,
src/storage/locks/rooted/children/handles.rs and its windows.rs child.
