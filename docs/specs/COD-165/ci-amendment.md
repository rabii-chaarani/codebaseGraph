# COD-165 proposed CI trigger amendment

Revision 0.1 · Status: proposal only · Owner: CI workflow · Related [COD-165](spec.md), [draft PR #809](https://github.com/rabii-chaarani/codebaseGraph/pull/809).

## Problem and desired outcome

The exact 5.2.0 `main` tree's `.github/workflows/ci.yml` listens to pull requests and pushes on `main` only. The active `dev` ruleset requires the GitHub Actions `required` check, so the reviewed alignment candidate cannot produce that check on a PR to `dev`. The PR currently has zero check runs. The goal of this amendment is to let the *same required CI graph* run for a PR targeting `dev`, while preserving all product source, required jobs, validation, release identity checks and `main` behavior.

## Exact proposed change

On the candidate branch only, add one item, `dev`, to `on.pull_request.branches` in `.github/workflows/ci.yml`. Do not add `dev` to `on.push.branches`: `classify` accepts pushes only for `main`, and the `required` job also rejects non-main pushes. Do not change those guards, any job, matrix, permission, workflow call, check name or repository ruleset in this amendment. The candidate will remain a descendant of exact `main` and old `dev`, and its *product tree* will equal `main`; its full tree will differ from `main` by this one workflow trigger line and the required execution evidence. The original candidate `0fe4ec42bf4e8c0443d3f88d13ed7024561c1d95` remains an immutable control.

The `classify` job's `pull_request` branch admits ordinary PRs to full mode; the main-only trusted release PR shortcut remains inapplicable. The `required` job checks PR identity and all mandatory job results for full mode without requiring `main` as the base. This is a source-based expectation, not a claim that the new PR run has passed.

| ID | Requirement | Acceptance and evidence |
| --- | --- | --- |
| CI-R1 / CI-A1 | Trigger the same required workflow for a PR targeting `dev`. | Exact one-line YAML diff; workflow syntax check; hosted PR run on final SHA produces Actions `required` from integration id 15368. |
| CI-R2 / CI-A2 | Keep main and product behavior unchanged. | Compare final candidate against `main`: only `.github/workflows/ci.yml` trigger line may differ; release controls and all required job definitions match. Run full hosted checks, including native Windows and macOS, then independent review of final diff and evidence. |
| CI-R3 / CI-A3 | Treat CI success as a necessary gate, not merge authority. | Preserve the active linear-history block and all branch rules until an expressly authorized branch procedure exists. Any failed, missing or stale required check leaves PR #809 draft and `dev` unchanged. |

## Decision boundary and recovery

Engineering_decisions authorized preparing this pinned technical amendment, not implementing it or changing branch protection. Commit this proposal and obtain an exact-revision technical approval before editing the workflow. A workflow failure is recovered by reverting this candidate-only line; no live store or released package changes. Even a passing `required` check cannot merge #809 while the active linear-history rule rejects its two-parent ancestry.

The separately required maintainer choice is whether to authorize a **one-time dev-only linear-history exception** for this alignment, with every other protection continuously enforced and the linear rule restored immediately after verified integration, or leave `dev` unchanged and PR #809 blocked. A permanent dev exemption is a different policy decision. No rule change, exception, merge or release is authorized by this document.
