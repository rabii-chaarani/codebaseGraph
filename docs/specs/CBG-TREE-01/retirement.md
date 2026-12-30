# COD-161 · D09 · R9 / A9 retirement

[Issue](https://linear.app/codebasegraph/issue/COD-161) · [Contract](spec.md) ·
[Architecture](execution.md) · [Coverage](tests.md) · [Migration](migration.md).
Base staging 7ec50e9ceaa01b56ffe9140a088f9688de632584 after D08.
Main cbf92991364f710e8d06c2a94a0ec857ebf15e9e, dev unchanged.
The maintainer superseded the original dev target with reviewed sequential
staging PRs and requires green CI for main. No release or live-store changes.

D09 makes D04–08 unconditional. Remove v5 execution, database ingestion,
semantic interpretation, document indexing, extensions and fallback even
when the former environment switch is supplied. Keep read-only legacy
identification, transaction recovery, lock, lease, configuration, inspection
and lifecycle formats needed to protect existing installations. Preserve
stdio, coordinator election, watcher and isolated syntax refresh supervision.
Use the existing generation snapshot and native query interfaces. Reject
retired requests at all public boundaries. Keep compilable negative tests.

## Execution brief and sole writers

All paths relative to this repository. Coordinator serializes Git and cargo.
Each owner writes its own regression cases before implementation. Record
red and green outcomes. No renaming a legacy implementation into a fallback
or moving one behind a test feature. No unchecked filesystem purge.

1. Read owner writes src/api/{catalog,catalog_support,contracts,core,facade,
   graph_read,normalization,presenter,presentation_support,syntax} files
   and subtrees, src/api/tests, src/adapters, src/agent_hooks and their
   module roots. Remove retired registry, read and presentation routes.
   Keep D07 invocation and descriptors as the only public contract, including
   hooks. Coordinate exports through coordinator. Preserve write dispatch,
   selectors, budget, deadlines and syntactic query cache. Keep coordinator
   session entry points where needed for syntax requests.
2. Storage owner writes src/storage only. Implement lifecycle-owned,
   idempotent retirement after validated syntax commit. Provide crate-private
   storage::maintenance::retire_syntax_legacy(repo:&Path,managed:Option<&Path>,
   db:&Path,manifest:&Path)->Result<bool,NativeError> returning pending.
   Caller holds D08 legacy writer authority. Recheck ownership, bindings,
   journal, active reference and protected readers, refuse ambiguous files,
   unverified leases or old processes. Never remove unknown bytes. Preserve
   migration recovery and disposal proofs. Retire only proven eligible
   obsolete product data. Exercise twice and verify held and foreign cases.
   Replace obsolete parser references in validation tests with format fixtures.
3. Package owner writes crates/xtask, crates/k-wiki, .github/actions/setup-native,
   conda-forge, release, README.md, docs/*.md and active user guides under
   docs excluding specs and decision history. Remove extension installation,
   packaging, feature and legacy command dependencies. Preserve independent
   checks and release controls. Document the public break and 7-tool contract.
4. Coordinator writes remaining src, assets, Cargo.toml, Cargo.lock, build.rs,
   tests and this spec directory. Retire database producers, phase workers,
   old caches, document grammars, mapping profiles and ontology artifacts.
   Wire migration and lifecycle, preserve materialization worker v2 for
   syntax refresh. Remove syntax_v6 and the environment switch. Keep manifest
   compatibility decoding only as needed. Verify clean packaging and callers.

## Acceptance and checks

- A9 producer and package removal maps to dependency/lock and package file
  inspection, forbidden producer references, closed internal worker commands,
  removed environment switch and syntax-only process checks.
- A9 public retirement maps to CLI/MCP/Rust/hook rejection assertions, syntax
  contract, install, watch and search fixtures. Leave original behavior tests
  intact unless their exact subject retires. Before replacing any retired
  case, record the original path and subject, equivalent assertion and owner.
  Preserve coverage of authorization, recovery, lifecycle, cancellation,
  concurrency, transport, confinement, fault scenarios and packaging.
- A9 safe cleanup maps to held-reader and unknown ownership preservation,
  postcommit cleanup twice, subsequent rebuild and restart. Keep unknown or
  still protected material reported pending. No retroactive trust of arbitrary
  paths or files. No active v6 store collection without lease proof.
- Bind workspace tests, strict Clippy, formatting, audit, package, policy,
  clone and method comparisons to final code. Require independent verification,
  adversarial and fresh final review. Document failures and aggregate drift.
  Hosted promotion, complete performance controls and release qualification
  remain D10. Maintainer retains closure.
