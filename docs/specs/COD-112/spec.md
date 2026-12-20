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
