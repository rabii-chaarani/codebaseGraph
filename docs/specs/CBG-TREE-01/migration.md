# COD-160 · D08 · Authorized syntax publication

[Linear](https://linear.app/codebasegraph/issue/COD-160) · [R8/A8](spec.md) · [controls](tests.md).
Base staging e9a847a4c535dfcc0af5f4a63e0b3551c16166b3. D04–07 own immutable
publication, source verification and read interfaces. Release 4.2.1 (53c8555)
and 5.2.0 (570d0cd) both used manifest 5 and configuration 3. Accept these
formats, supported managed config 2 and fresh destinations. Fail closed
on unknown versions, unsafe roots or conflicting destination selectors.
Do not grant schema 1 writes, import old payloads or delete legacy files.

D08 makes v6 the default, including isolated processes. Through D09 only,
explicit CODEBASE_GRAPH_AST_V6=0 runs unchanged v5 regression controls
in dedicated test processes. Never infer mode from disk or fall back.
The mixed-process test explicitly selects that old control. Remove the
control and replace superseded expectations with corresponding v6 checks
in D09 before main. Preserve D07 .codebaseGraph/syntax-v6 for the
repository. Keep existing destination writer locks and recover legacy
transactions before publication. Direct and managed use one v6 active
reference to an immutable inventory binding every tree. Use one Direct
v6 publication journal for the base and successor. Never give a v5
reader a v6 manifest. All legacy retirement stays pending D09 lifecycle
proof and protected-reader checks. No forced retirement, release or live use.

## Assignments and acceptance

- Storage owner writes src/storage/syntax/{mod,files,inventory,journal,checked}.rs
  and new tests below that directory. Extend Writer with
  publish_checked(self, inputs: Vec<SyntaxInput>, direct: bool, validate: impl FnOnce() -> Result<()>)
  returning Result<SyntaxRefresh> (NativeError). Recover only validated journal
  records, verify installed receipts and indexes before committing, validate
  source and base last, preserve old leases and reject stale state. Cover
  both sides of interruption, fault injection and retry. Keep D04 API.
- Scan owner writes src/scan.rs and src/scan/syntax.rs plus new tests in
  src/scan/syntax/. Expose crate-private scan::syntax::collect(&NativeSyntaxMaterializationRequest)
  returning Result<Vec<SyntaxInput>, NativeError>. Use existing selection,
  confined stable UTF-8 loading, no spooling, skip Markdown/MDX, canonical
  grammar profiles without semantic mappings. Use the compiled fingerprint
  shared with D07 (coordinator moves owner into src/parser/tree_sitter/fingerprint.rs
  and re-exports via api). Verify filters, inaccessible sources and no
  out-of-root traversal. Hints cannot narrow a complete refresh.
- Coordinator owns integration and tests in src/api/{materialization,refresh,
  lifecycle,core,context,syntax}, src/api/{materialization,syntax}.rs,
  src/parser/tree_sitter{.rs,/fingerprint.rs}, src/storage/{managed/write/admission,
  direct/admission}.rs, src/materialization_worker, src/adapters/cli/materialization,
  tests/{syntax_api,syntax_migration}.rs and this spec directory. Route install,
  build, authorized startup and watch through one migration path. Hold destination
  authority throughout, preflight free space without deletion credit, revalidate
  selection, hashes, identity and legacy base, reject unbound legacy worker
  requests. Test isolated managed and Direct fixtures, source changes, ENOSPC,
  restart, no-op, non-mutating reads and error preservation.

161 baseline unit controls passed. Require red/green, isolated process checks,
unchanged v5 controls, strict Clippy, formatting, no new clones or method
findings, per-file rationale for aggregate metric drift, independent correctness
and performance checks, adversarial and final review. Sequential staging PR
only. Reconcile full suite, release controls and hosted CI before promotion.
