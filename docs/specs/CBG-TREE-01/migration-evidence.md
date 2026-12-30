# COD-160 · R8/A8 · Linux staging evidence

See [approval](migration-approval.md). Base e9a847a4c535dfcc0af5f4a63e0b3551c16166b3.
Use isolated temporary repositories throughout. No live rollout. D09 owns
retirement, D10 owns combined release controls and hosted checks for main.

## Component metrics

The comparison includes unchanged vendor and prior syntax code. The following
file-level complexity, logical line count and maintainability deltas belong to this issue. Paths
are relative to src. No threshold, baseline or exclusion changed.

- api/context/identity.rs exposes the bound Direct pair. runtime/managed.rs
  validates raw storage ancestors before canonicalization.
- api/core/normalize.rs rejects ambiguous requests. completion.rs prevents
  legacy cleanup. materialize/execute.rs routes read-only plans.
- api/lifecycle/config/persist.rs preserves selection and destination fields.
  setup/write.rs forces syntax admission even on repeat installation.
- api/materialization/execution/dispatch.rs branches before legacy binding.
  migration.rs sequences authorization and publication. migration/authority.rs
  locks both modes on transition and compares legacy observations.
  migration/destination.rs roots directory bootstrap and verifies ownership.
  migration/selection.rs rechecks membership, fingerprints and disk space.
- api/refresh/destination.rs rejects overrides. service/observation.rs
  distinguishes publication from legacy database writes.
- api/syntax.rs centralizes selector checks and the temporary test switch.
  syntax/catalog.rs shares compiled fingerprints. syntax/read.rs checks
  the ownership receipt without initiating migration.
- materialization_worker/marker.rs observes the syntax reference.
  publication.rs verifies the successor when an isolated result is lost.
- scan/syntax.rs handles stable source loads, filters and grammar choice.
  syntax/tests.rs retains individual confinement and selection regressions.
- storage/managed/write/admission.rs reuses producer checks without
  starting a legacy run. storage/syntax/mod.rs exposes checked publication
  and verification on existing handles. files.rs checks installed bytes.
  inventory.rs verifies frame reuse and postings. journal.rs distinguishes
  precommit, committed and ambiguous records. checked.rs orders checks
  around the atomic replacement. checked_tests.rs keeps separate fault
  cases, including journal substitution and loss of a staged inventory.

Keep these checks with their owners. The temporary dual dispatch and
legacy regression switch must leave before promotion.

## Reproduction

Use Linux x86-64 and the pinned Rust workspace dependencies. Set a separate
CARGO_TARGET_DIR and CARGO_INCREMENTAL=0. With the v5 switch unset, run

```sh
cargo build --locked --lib --bin codebase-graph
cargo test --locked --lib -- scan::syntax:: storage::syntax:: api::materialization::migration:: parser::tree_sitter::named lost_result_requires_changed_syntax_publication empty_syntax_publication_is_not_a_noop --test-threads=2
cargo test --locked --test syntax_migration --test syntax_api -- --test-threads=1
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings -D unused -D unreachable-code
ast-metrics review --base e9a847a --report-json /tmp/migration-review.json
jscpd src crates tests --format rust --baseline-from-ref e9a847a4c535dfcc0af5f4a63e0b3551c16166b3 --fail-on-new-clones=0 --new-only --min-lines 5 --min-tokens 50
```

The process suites here used rustc --test with the workspace debug library,
serde_json and CARGO_BIN_EXE_codebase-graph set to the built executable.
The v5 control used the exact names from the 161 baseline library tests in
api::core, api::lifecycle, api::materialization, api::refresh and
storage::syntax with CODEBASE_GRAPH_AST_V6=0 in a separate process.

The initial isolated baseline lacked pending migration status. Further
regressions reproduced wrong install metadata, missing changes, accepted
database overrides, unowned writes, invalid legacy generations, stale
configuration, inconsistent plans, interrupted mode changes, lost worker
results and incorrect no-op reporting. Independent checks caught a missing
inventory blocking retry and a late edit during a second full decode. The
writer now verifies content before source revalidation, then checks fixed
file stamps, journal ownership, lease and base before replacing active.
Concurrent changes after the final observation remain possible on a mutable
working tree. Readers check freshness and subsequent refresh converges.

The earlier full workspace run on D03 failed six legacy process lifecycle
cases in refresh_recovery_process. D08 does not certify the full workspace.
Track these through D09 retirement and D10 reconciliation before main.

## Independent verification on 3bc4f340bf9658373b03cbcdf4b6c9521e08d23c

Linux debug binary SHA-256
2af64e65d8714739c6fe370bccc2effae0f340068c400e4841250c4dd70e61f8.
The 24 injected cases covered both storage modes and both release layouts.
The verifier killed the process before and after switching active, returned
ENOSPC at replacement, changed source and legacy bytes, and substituted
the active reference. It also damaged staged frames and moved the Direct
inventory after journal sync. In the last case the writer refused commit,
left the previous generation active and removed its own pending record.
Retry succeeded. Both modes rejected an edit before the final source check.
The second decoding pass after that check was absent.

The verifier used synthetic 4.2.1 and 5.2.0 layouts and a genuine v5 store
produced by the isolated legacy control, not historical release binaries.
CLI health, MCP startup, health, shutdown and watch preserved all 65 legacy
fixture files including held and obsolete generations. Disabled startup
left migration pending. Leader startup and explicit watch published v6.

| 64 Rust files | Cold ms | Median no-op ms | Median one-file edit ms |
| --- | ---: | ---: | ---: |
| Direct | 535.57 | 114.83 | 194.53 |
| Managed | 363.98 | 116.32 | 208.18 |

Five alternating no-ops and edits per mode on a shared debug runner.
Each no-op added zero bytes. Each edit rebuilt one file. Syntax storage
grew from 96,377 to 339,929 logical bytes and from 319,488 to 585,728
allocated bytes in both cases. Old immutable objects remain for D09.
These results do not qualify production latency or release footprint.

## Staging decision

Rust 1.98.1. On the implementation SHA above, all 29 focused library tests,
161 baseline controls, ten migration process cases and the syntax API contract
passed. Strict workspace Clippy, formatting and diff checks passed. jscpd
reported zero new clones. The full ast-metrics report is not green. The
changed paths had zero method findings and 43 aggregate findings across
28 files, matching the conditional Engineering Decisions staging approval.
Independent verification, adversarial review and final review used
gpt-6.3-astra/high under the explicit maintainer override. Both reviewers
cleared the corrected source. The only subsequent change is this evidence.
The final independent run observed leader publication before the first
health call. Fault injection exercised single faults. Compound failures
with unprovable journal ownership still require inspection.
