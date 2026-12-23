# COD-151 execution and qualification

[COD-151](https://linear.app/codebasegraph/issue/COD-151) implements
[CBG-DISK-04 revision 0.1](https://github.com/rabii-chaarani/codebaseGraph/blob/d0f29e88887cbed0cf71bb77291e6cb3c5e5439b/docs/specs/CBG-DISK-04/spec.md)
on main 5.2.0 at `39ecad3eea8b028c2578aea58c63df0eb49b6b33`.
The [backlog approval](https://github.com/rabii-chaarani/codebaseGraph/blob/d26cfea25a6d47ecf0583821eeaf9e21d1d1544b/docs/specs/CBG-DISK-04/approval.md)
covers the spec. The maintainer requested implementation and delegated
technical approvals. The engineering decisions agent approved profiling,
then approved this scoped change for a draft PR. Closure remains with
the maintainer. No dependency on the other disk PRs.

## Profile and decision

On Linux a serial 1 MiB spill trial produced 14 private staged runs.
Replaying 21,226 length-prefixed records in RawKey and reader order
gave 8,724,480 bytes allocated. At 50%, 75% and 99% of records,
fully consumed files accounted for 1,482,752, 4,448,256 and 8,052,736
bytes. Streaming each captured file through Zstandard level 3 and back
reproduced the bytes with 876,544 compressed bytes rounded to 4 KiB.
The subprocess loop took 1.19 seconds and maximum child RSS was 17,904 KiB.
These are isolated estimates. Avoid adding a codec window per reader.

- D04-A1/A3, resp-100/231/238/273. The staging writer owns final stream
  retirement. Release each final input only at clean EOF on the pull after
  consumption. Keep intermediate merge groups until output finalization.
  Preserve framing, ordering, COPY, search, artifact encoding and coverage.
- D04-A2, resp-71/270. Materialization execution owns the advisory after
  no-op selection and before staging. Use process-available space and
  prior output allocation grouped by actual volume. Temporary demand is
  unknown. Take no credit for reclamation. Use existing worker progress
  and response diagnostics without changing eligibility.
- D04-A4, resp-108/109/232/233. Keep publication, leases, recovery and
  terminal cleanup unchanged. Verify replacement safety and fault behavior.
  The coordinator owns implementation and new tests. Independent verification
  and final review are separate. No existing test or workload limit changes.

## Implementation and reproduction

- D04-A2. `src/api/materialization/execution/pipeline.rs` invokes
  `execution/space` after refresh selection. It groups the nearest existing
  directories of candidate, manifest, staging, phase workspace and cache
  paths by volume. The prior database, manifest and declared search files
  count once by physical identity. Missing parts invalidate the estimate.
  This is a lower bound with no temporary forecast or promised fit.
  The worker's scoped build ID routes the notice over validated progress
  frames. Keep the same diagnostic in the response, including compact refresh.
- D04-A3. In `src/staging_writer/spill`, the final stream pins its directory
  and opens fixed relative names. It assumes cleanup only after all readers
  initialize. Refill at clean EOF closes that reader and requests removal
  with its identity. Drop uses the same guard. Intermediate runs still
  survive through successful output finalization. This relies on private
  directories and the existing rooted unlink contract. POSIX identity
  checking and unlink are separate operations.
- D04-A4. `src/execution/run/failure.rs` carries staging and search I/O
  context to the publication adapter. The engineering decisions agent
  approved this after injection reproduced bare OS errors. The public
  pipeline keeps the original native error. Structured source changes,
  scan retries, database errors and cleanup authority stay intact.

### Focused checks on Linux x86-64

Run `cargo test --workspace --lib --locked -- staging_writer:: search_index::
api::materialization::execution:: materialization_worker::tests::
materialization_worker::advisory:: execution::run::failure::` on the candidate.
All 87 selected tests passed. No existing test changed. The original stream
failed the new tests for retirement after the first return and preservation
of a substituted name on abandonment. Tests also cover a partial length
prefix, retention by intermediate readers, multi-level merges, jumbo records,
ties, failed open, bounded worker frames and checked arithmetic. Policy cases
cover below/equal/above the prior allocation, unavailable capacity, absent
history, duplicate identities, overflow and separate volumes.

Use an isolated Direct repository with one Rust source and an existing
search-enabled graph. Restrict interposition to that fixture. Return one
available block from successful Linux statvfs calls. For each fault, force
write to return ENOSPC on the selected private path only. Compare hashes
of the database, six search files and manifest before and after failures.

- Main emitted no warning. The candidate reported 4,096 bytes available
  against 5,578,752 independently counted allocated bytes. Plan and idle
  watch left the published inventory unchanged without warning.
- On explicit changed builds, target `/staging/.runs-` and
  `.candidate.search.` separately. Each preserved the published files and
  reported OS error 28. The phase assertions failed before the terminal
  change, then passed for staging and search. With the fault removed and
  capacity still low, the build published. The same single advisory appeared
  on stderr and in JSON diagnostics.
- An earlier broad staging fault in watch hit source snapshotting before
  the pipeline. The existing three-attempt snapshot error retained errno 28.
  With another pending edit, a run-only fault produced the warning and
  staging error, preserving published hashes. Retrying watch without the
  write fault rebuilt one file. The following idle watch skipped publication.
- A preliminary standalone executable linked a stale library during another
  build. Its retry encountered a guardian startup rejection. Discarded those
  results and relinked against the tested workspace library. The measured
  candidate SHA-256 is
  `787fd985b10274533d5bbcf8e3b27a9638c2c361fed6212219a0d84243712cea`.

### Allocation and parity procedure

Use a fresh Direct state per cold build on one Linux overlay volume
(device 27, 4096-byte fragments), with a separate empty TMPDIR on that
volume. In src/lib.rs use k=7 and i=0 through 199. In src/extra.rs use
k=8 and i=0 through 99. Substitute decimal values for K and I below,
one pair per i, UTF-8 with LF.

```rust
/// Repetition and non-ASCII accents café numéro I
pub fn alpha_K_I(value: u64) -> u64 { let local = value + I; local + K }
```

Run `build --repo-root "$root" --no-git --mode full --single-thread
--spill-chunk-mib 1 --json` at the same absolute root. Reopen for ordered
function IDs, syntax and connectors, an exact PK and semantic, syntax and
hybrid ranking for alpha_7_0. Resume the third state of each series after
reopen with mode changed, replacing the first value + 0 with value + 300.
One file rebuilds and one reuses cache. A separate matched parallel cold
pair with `--parallel --no-fts` returned the same 300 ordered IDs, digest,
8,118 nodes, 15,611 edges, 31,222 connector rows and 34,303,068 spill bytes.

[runs.csv](runs.csv) records the controls (b), candidates (a) and edits.
Sizes are bytes except maximum wait4 RSS in KiB. Output bytes use Linux
wait4 output blocks times 512, an I/O accounting proxy. Spill bytes count
product writes. Retained is sampled at process exit, before reopen.
[observations.csv](observations.csv) extracts simultaneous category totals
at start, peak, staging peak, primary-run changes and exit. Use st_blocks
times 512 once per device and inode per scan across graph state, TMPDIR and
detected deleted-open process descriptors. Include prior staging leftovers
on edit. No held leases in this Direct series. Unobserved scratch categories
may fall between scans. Inotify with 60 ms coalescing and 180 ms polling
does not provide atomic samples. Actual scan times and gaps under load
appear in the tables. These observations cannot establish reference peaks.

## Quality and remaining gates

`cargo fmt --all -- --check` and `ast-metrics lint .` passed.
`jscpd --gitignore --silent --reporters json` matched all 70 baseline
file pairs and fragments (2,910 duplicated lines).
`cargo clippy --workspace --locked --all-targets --all-features --
-D warnings -D dead_code -D unused_imports -D unreachable_code` passed.
Graph and caller checks covered the execution entry points, staging and
database handoff. The public pipeline and publication adapter use one
implementation. Removed the path-only final stream cleanup. No new public
API, dependency, limit or configuration. No Scryer or wiki update.

The full baseline `cargo test --workspace --locked --no-fail-fast` remained
incomplete during verification. Failures included auto and poll watch,
native refresh startup, permission retry, FIFO containment and interrupted
referenced-backup payload restore (1,151 library tests passed, six failed, two ignored).
The daemon-free prompt hook also failed. No full-suite candidate pass claimed.
The first a2 attempt stopped before publication with a guardian control
capability or command rejection and reported empty containment. Kept that
failure separate, then restarted a2 from empty state.

Do not close D04-A1–A4. Reference hardware and data, gap-free lifetime
coverage, native platforms, quota and physical multi-volume behavior,
exhaustion and cancellation at every COPY, checkpoint and publication
boundary, worker kill with held leases, restart and eventual authorized
cleanup still need qualification. Roll back by reverting the code change.
No format migration or removal of persistent state is needed.

## Independent Linux results

The verifier observed a reduction in staging. The measured whole-build
target **failed**. In the three cold pairs, the largest candidate staging
peak was 24,752,128 bytes against the smallest control of 28,106,752
(3,354,624 bytes or 11.94% lower). Primary run allocation fell from
13,107,200 bytes to zero in one observed step on every control and in
10, 11 and 12 steps on the candidates. Every sampled cold maximum for
the whole build occurred with zero private merge bytes. The largest
candidate absolute and additional peak was 83,947,520 against a control
minimum of 83,673,088, exceeding the strict threshold by 274,432 bytes.
No credit is taken for future COPY or generation retirement.

All six successful cold runs agreed on source hashes, graph summaries,
connector counts, manifests, reopened query rows, exact PK and ranked
results. The 55 COPY names and sizes before reopen matched. Maintenance
after reopen changed which staging files remained, including among
controls. Shared staging files matched by SHA-256. All six wrote 35,894,477
product spill bytes. Host contention varied across runs. No inference
about speed or memory improvement from these timings.

The single edit pair had identical active graph and cache allocations.
Starting total differed by 4,096 bytes due to prior COPY and controls.
Combined staging fell from 40,525,824 to 36,597,760 bytes and current-run
staging at those observations fell from 28,372,992 to 24,571,904.
Additional allocation peaked at 69,525,504 bytes in both. Absolute peak
and retained bytes were each 4,096 higher on the candidate. One reuse
and one rebuild produced identical public results, 55 current COPY names
and sizes, and matching current staged file hashes. Descriptive only.

The independently verified implementation is
`bcf11b4793b04eb10478d4b544ec3b12c19c19d2`.
Seven additional tests passed with the same library test binary and
`CARGO_BIN_EXE_codebase-graph` set to the candidate. Reproduce with
`--test-threads=1` and these filters.

- direct_recovery_restores_real_graph_and_search_after_sidecar_rename
- resolve_runtime_recovers_direct_pair_before_returning_read_lease
- oversized_native_error_preserves_query_vs_explicit_checkpoint_boundary
- dc_s2_public_pipeline_keeps_use_guards_through_final_result_assembly
- dc_s2_pure_planning_does_not_create_use_coordination_files
- dc_references_direct_current_and_recovery_manifest_preservation
- dc_s5_real_reader_lease_protects_predecessor_until_release

## Review follow-up

The fresh GPT-6.2 Sol Max review identified three issues. The engineering
decisions agent approved nonspooling refresh preflight and a bounded
diagnostic mirror. Focused review found no remaining confirmed P0–P3
defects on `a11c57d7e3ec9988fcef4cb6a4dae65523965efc`. The final Linux
binary has SHA-256
`c9ea32cf0a7309ad0fe1dd7ea44f1e3ecd928608389767c76d4f8eb20244eabd`.
The above cold and incremental profiles belong to bcf11b4. The follow-up
leaves merge, COPY and publication behavior intact. It was rechecked
separately. Add `execution::refresh_tests:: execution::plan:: scan::tests::`
to the focused command above. All 108 selected tests passed.

- D04-A2. The bound refresh plan now uses the same source discovery
  without spooling. Dirty refreshes take fresh stable snapshots after
  the advisory. Public plans and explicit builds retain their existing
  scan. Setup metadata I/O can still precede the estimate. With a known-low
  database and unavailable scratch on the same device, the warning was
  originally lost. The new regression passed after grouping unknown probes
  separately.
- D04-A2/A4. Before the fix a watch snapshot fault preceded any notice.
  Independent Linux tracing observed the low-space mirror 74 ms before
  the first snapshot directory creation. The subsequent ENOSPC left the
  old graph, manifest and both active artifacts unchanged. Idle watch
  skipped publication and snapshot writes without a warning. A separate
  manual retry on the intermediate build encountered guardian startup
  rejection. Final manual retry published one pending edit then skipped
  a second, idle refresh.
- D04-A2. An unread stderr stopped manual watch before staging. A single
  lazy sink with eight queued lines now mirrors notices without blocking
  the worker progress drain. The response keeps its diagnostic. The mirror
  can drop messages on backpressure, unavailable stderr or fast exit.
  The final fault reached a staging write while the stderr pipe remained
  full. Unread and broken sockets passed the subprocess regression.
  Ordinary terminal error printing can still block. Live worker cancellation
  with a blocked sink remains unqualified.
- D04-A3. The final parallel changed build without search published with
  4,096 reported bytes free versus 44,343,296 previously allocated. The
  warning appeared once on stderr and in the response. Digest, counts,
  spill bytes and 300 ordered IDs matched the full control.
- The broad baseline also failed the twenty-client coordinator takeover
  test. Independent platform qualification remains outstanding.
- Independent poll recovery changed two files while delivering one hint.
  Both first-attempt snapshot hashes matched the changed sources. A
  guardian rejection interrupted that attempt. Automatic full reconciliation
  published both edits and reopened with both new function rows and correct
  manifest hashes. The next idle watch preserved payload hashes, identity
  and modification times. This verifies recovery and one-hint discovery,
  without claiming first-attempt publication.

## Second trial · early JSON retirement

The [approved trial](input-approval.md) at
`67e1cd54cfe062b647ee0badb6ceda0256e84821` keeps the first trial's
merge and advisory behavior. The production staging writer records
exclusive JSON output identity. The isolated database writer reports
successful statement ordinals to the run owner after search and worker
completion. Only a unique, unchanged, proven input can be released.
The terminal collector reconciles the surviving receipt. See
`src/staging_writer/result/consumption.rs`, `src/db_writer/write/observed.rs`
and `storage/maintenance/lifecycle/controls/workspace/output/completed/consumed`
under src. This path retains CSV, failed inputs and unproven files.

### Independent Linux measurements · D04-A1/A3/R5

Repeat the Direct procedure above with binary SHA-256
`3096aa76046e5deb9a2b12e18202ccd63f5a638e8d8ac689ba0d08b7d7aa6e72`.
See [second trial runs](json-runs.csv) and [simultaneous observations](json-observations.csv)
with the same units as the first trial. A JSON decrease identifies a
drop in observed JSON file count, including when other files grew.
Use b1–b3 in runs.csv as the frozen controls. An additional fresh
control peaked at 83,714,048 bytes. All cold starts were empty.

The largest sampled candidate absolute and additional peak was
73,986,048 bytes, 9,687,040 bytes (11.58%) below the smallest frozen
control. Every candidate decreased from 23 JSON inputs to zero in 23
observed steps. All 32 CSV inputs remained through process exit.
Exit allocation fell by 9,965,568 bytes in every pair, exactly the
allocated JSON inputs in the control. All 55 ordered COPY statements,
CSV hashes, connectors, manifest results, graph digest, ID queries and
rankings matched. Each cold candidate wrote 35,894,477 product spill
bytes. The first attempt at json-3 hit a guardian failure. A clean
retry supplied the third successful pair.

The fresh control was faster than every candidate. RSS and output
block counts varied in both directions across the combined controls.
Sampling gaps reached 4.494 seconds on the three candidates. This is
evidence of shorter lifetimes and lower sampled peaks on the Linux
fixture. It cannot exclude unsampled peaks, establish full retirement
or substitute for the original reference rebuild.

The fresh control edit hit guardian startup rejection. The first
candidate edit lost the supervision receipt and preserved its active
files. A new cold setup and clean edit succeeded. Against b3-edit the
starting footprint was 9,953,280 bytes smaller. Additional sampled peak
fell from 69,525,504 to 59,559,936 bytes (14.33%). Absolute peak fell
from 153,190,400 to 133,271,552. One rebuilt and one reused partition
gave identical graph results, all 55 ordered COPY operations and 32
current CSV hashes. The edit took 664.392 versus 480.764 seconds, with
610,304 more output bytes by wait4 and 9,924 KiB lower maximum RSS.
This is one edit pair with different initial allocations.

### Interruption and recovery · D04-A4

On the same Linux binary, use a one-function Direct root, full serial
build without search, and keep an independent native reader open.
Change the function and stop the second COPY worker with SIGKILL at
the debug phase barrier. Repeat with a single ENOSPC on the worker's
candidate WAL write. In each case the successfully loaded file.json
was gone, the failed function.json remained, old and fresh readers
returned the original function and both published hashes matched.
The clean retries published the edits. A separate fault writing the
database itself exposed the [checkpoint prerequisite](checkpoint.md).
These tests inject write failures on isolated scratch paths. They
do not measure physical filesystem exhaustion.
