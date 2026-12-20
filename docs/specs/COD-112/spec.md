# COD-112 · Full CI for the combined change

Only PRs targeting main and pushes to main start CI. A stack consists of
child PRs into intermediate branches and one integration PR into main.
Keep all six PR activities, test the current merge revision, and preserve
COD-108 classification, required jobs, platform coverage and release gates.

## Acceptance before rollout

* Replay measured Windows cases from run 50559234200. Reduce the largest
  estimated serial load across the four existing shards per cohort, with
  no increase in the overall maximum. Prove exact, disjoint coverage,
  including unseen cases. Keep focused preflight and doctests once.
* Cache only compatible native dependencies. A cold run must still build
  and test everything. A repeat on the same inputs should reuse OpenSSL
  and Rust dependencies and reduce setup plus compilation time. Check
  changed inputs and unavailable caches. Never reuse release outputs.
* Measure setup, compilation, fixtures, product work and cleanup separately
  before changing slow tests. Keep deadlines, assertions and serialization.
* Keep the three Mac cohorts. Compare runnable wait separately from
  execution and retain the existing artifact dependency barrier.
* Compare equivalent hosted cold and warm runs including cache size,
  transfer time, runner minutes and end-to-end variation before claiming
  a speedup. Require green Windows and Mac runs, local platform checks
  and independent review before rollout. No runner or plan changes.

## Baseline and replay

[Run 50559234200](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/50559234200)
used 3a9144c7. All 15 native test jobs and both artifact jobs succeeded.
The overall run was cancelled, so this is timing evidence only. Native
jobs consumed 561.1 runner minutes, including 414.8 for Windows tests and
118.4 for Mac tests. The Mac artifact waited 119m46s after becoming
runnable and ran 8m44s. Mac test queues were 45s, 10m54s and 14m51s.
There were 32 cleanup CI runs created between 00:20 and 01:45 UTC on
December 20. This shows competing demand but cannot establish an account
concurrency cap. Remove redundant child runs first and retain PR cancellation.
Do not serialize unrelated integration PRs or expand the Mac matrix.

Windows generation job 156005789021 spent 11m05s compiling native tests.
The fixture and ten publication iterations reached collection in about
31s. The remaining 2,038s included at least 5,569 health subprocess calls,
maintenance and final assertions. The first 64 calls took 22.5s. Each
call checks real product state. Logs cannot isolate subprocess launch
from maintenance CPU time. Job 156005789040 compiled in 11m52s and spent
about 38 minutes in the twenty-update case. Mac job 156005788874 spent
1,797s in refresh_recovery_process alone. Preserve these tests unchanged.

To refresh windows.txt, take the twelve serial Windows test logs for one
revision. Exclude focused preflight and doctests. Measure from each
harness start or preceding completion through the next successful test,
including captured diagnostics. Retain intervals of at least five seconds,
rounded to seconds, with original shard, exact name and cohort. These
estimates include harness overhead. Use 0.1s for other names and reserve
842s on unit shard one when measured unit names are present. Schedule
longest first per Cargo listing, breaking ties by name then shard index.

Run `cargo test --locked -p xtask replay_windows -- --nocapture`.
Peak estimated seconds on the retained sample were as follows.

| Cohort | Previous | Replay |
| --- | ---: | ---: |
| Unit including preflight | 2450 | 2263 |
| Generation | 2069 | 2069 |
| Integration | 934 | 657 |

The single longest generation test bounds this cohort. Replay excludes
queueing, build time and short tests. It cannot predict hosted elapsed time.

## Hosted verification

Compare job created, started and completed timestamps and step intervals
from the Actions jobs API. Repeat the same integration head after the first
successful run. Record cache bytes, restored keys, vcpkg binary restores,
Cargo build times, test reports, smoke time and aggregate execution minutes.
Check a fresh toolchain or lock change for key separation. Compare a cold
miss with warm reuse and unavailable cache service logs. Inspect the main
push separately because PR caches are scoped to their merge refs. Only
native test jobs restore Rust dependencies. Artifact jobs still build on
fresh runners. The vcpkg ABI check runs on every Windows setup.
Record actual cost only if billing data is available.
