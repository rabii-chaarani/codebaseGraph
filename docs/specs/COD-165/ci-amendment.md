# COD-165 · CI admission for dev alignment

Revision 0.2 · Status: proposed · Owner: CI workflow and repository policy · Related [COD-165](spec.md). The [revision 0.1 approval](ci-approval.md) binds old main `39ecad3` and a one-line workflow change only; it does not approve this revision.

## Problem and desired outcome

Current main `570d0cd234b8e3d8b3c20e4775965a7ae261b49e` runs the required CI workflow for PRs to main only. A PR targeting dev cannot produce the required check. The earlier one-line dev trigger candidate `243b7d57f5949c88dc5cd73d842d0f129e6f38fa` produced hosted runs but failed the canonical xtask repository policy: `crates/xtask/src/workflows/triggers.rs` allows only main, and `crates/xtask/src/tests/entrypoint.rs` asserts that main is the only integration base. That candidate also inherited main's ammonia audit advisory, since patched separately in COD-166.

Admit PRs to exactly main and dev to the same required CI graph. Preserve push on main only, full-mode CI classification for ordinary dev PRs, all mandatory jobs and tests, release guards, action permissions and unknown-base rejection. This amendment is a prerequisite for testing the alignment; it does not resolve protected-branch ancestry.

## Exact source scope and owners

1. In `.github/workflows/ci.yml`, add `- dev` only under `on.pull_request.branches`. Do not add dev under push.
2. In `crates/xtask/src/workflows/triggers.rs`, change the canonical permitted PR base set and corresponding diagnostic to exactly `main` and `dev`. The existing CI-mode guard consumes this set; do not create another list.
3. In `crates/xtask/src/tests/entrypoint.rs`, replace the old main-only policy assertion with an observable main-and-dev assertion. Test that unknown bases and push changes remain rejected, using existing policy tests where they already cover this.

No other source file, workflow job, matrix, check name, permission, release filter, `Cargo.lock` field or runtime product file may change. The pure alignment control must equal exact refreshed main tree. The final candidate may differ from that tree only in these three files.

## Requirements and acceptance

| ID | Requirement | Observable scenario, verification and evidence |
| --- | --- | --- |
| CI-R1 / CI-A1 | Trigger full required CI for a PR to dev. | Parse the exact workflow; assert PR branches are `[main, dev]` and push remains `[main]`. A hosted PR run on final candidate SHA and dev base produces Actions `required` from the existing workflow, with all mandatory jobs selected. |
| CI-R2 / CI-A2 | Keep policy and main behavior coherent. | Red test fails on the current main-only allowlist; green test passes after its canonical update. Repository policy accepts exactly main/dev PR branches and rejects additional/privileged bases. Main PR CI remains selected. Compare final diff to the three-file allowlist. |
| CI-R3 / CI-A3 | Preserve complete verification and separate merge authority. | Full hosted checks, including audit and native Windows/macOS, and independent review pass on exact final SHA. A failed or absent check leaves dev unchanged. Passing CI does not authorize a linear-history exception, merge, release or syntax feature promotion to main. |

## Failure and recovery

If policy, CI, parity or review fails, retain the current remote dev and revise the candidate under a newly reviewed SHA. Reverting the three-file candidate change returns the exact main tree. No test waiver, required-check bypass, force update or branch-protection mutation is part of this amendment.
