# COD-165 protected delivery decision

Status: proposal only; no branch-rule mutation or dev merge authorized. Prepared for the maintainer's policy decision after final CI and review of [PR #811](https://github.com/rabii-chaarani/codebaseGraph/pull/811).

## Verified live constraints

At the COD-165 candidate baseline, shared active ruleset `26100127` applies to both `~DEFAULT_BRANCH` (main) and `refs/heads/dev`. It enforces deletion and non-fast-forward protection, required linear history, pull request review (including resolved threads), code-quality warnings, and strict GitHub Actions `required` status checks. Its pull-request rule permits only `squash` and `rebase` merge methods. Repository-wide merge commits are enabled.

The approved alignment commit `e420d476a68ea356f589181d24763a2d7f9e714a` has exact current main `570d0cd234b8e3d8b3c20e4775965a7ae261b49e` as first parent and exact old dev `b4cc893f8c65b9c0a5ec7f5e3b7bb8f2c4793d4f` as second parent. Squash or rebase of [PR #811](https://github.com/rabii-chaarani/codebaseGraph/pull/811) would lose that exact ancestry. Removing only `required_linear_history` from shared ruleset `26100127` would both affect main and still leave merge commits disallowed. It is not the proposed path.

GitHub's current PR test merge `a738e009384736ab3e1fa8e92ab94987ea3aaf9e` has old dev first and candidate `0c4ea4b72db95d5d08724814c8a7e3b7929e7481` second; its tree `4b0655ccece4688725c50b0d541ab2af0a94edb7` exactly matches the candidate. A normal merge commit therefore has a concrete tree and ancestry shape to verify, without requiring the delivered dev tip itself to be the pure alignment control.

## Recommended one-time dev-only path, if expressly approved

1. Recheck exact main, dev, PR head, final hosted checks, independent reviews and absence of unresolved threads. Keep PR #811 draft until those gates and the policy decision are satisfied. Preserve a JSON copy and digest of the current shared ruleset for exact restoration.
2. Create an active temporary ruleset applying only to `refs/heads/dev`, copying every applicable shared rule and parameter except `required_linear_history`; set `pull_request.allowed_merge_methods` to `[squash, rebase, merge]`. Retain `required` check, strict freshness, non-fast-forward protection, review, code quality and no bypass actors. This initially overlaps the shared rule, so no protection gap occurs.
3. Remove only `refs/heads/dev` from shared ruleset `26100127`'s condition, leaving `~DEFAULT_BRANCH` and all main protections unchanged. Confirm the effective dev protections and that the only differences are linear history and merge-method permission. Minimize the exception window and do not merge another PR during it.
4. Convert PR #811 from draft after all gates pass. Pin its reviewed head SHA and use the ordinary GitHub PR merge-commit method, not admin bypass or direct branch update. The resulting dev tip may be a GitHub wrapper with old dev as first parent and the candidate as second. Verify both old tips are ancestors, the delivered tree equals the reviewed candidate, the retired HTTP files are absent, and the required check passed on the merged revision where applicable.
5. Restore `refs/heads/dev` to shared ruleset `26100127` before disabling/deleting the temporary dev rule, so protections overlap during restoration. Verify both main and dev have their original effective rules, no bypass actors were introduced, and the final dev tip and CI evidence are recorded.

This procedure requires a distinct maintainer decision because it temporarily permits merge commits on dev. It does not authorize a release, promotion to main, force push or waived check. On an aborted or no-merge path, restore shared dev coverage while the temporary rule remains active, verify the original protection, then retire the temporary rule. If overlap restoration fails, leave the active guard in place, block merges and disclose the exact state. If any other operation or verification fails, keep the currently active protective rules in place, stop integration and escalate the exact state; do not remove the remaining rule to force progress.

## Alternatives and consequences

- **Retain both branch tips and deliver through the recommended window:** fulfills the approved ancestry and main-tree outcome while briefly allowing merge commits on dev. Requires an explicit policy exception and careful restoration.
- **Keep the current rules and revise the ancestry contract:** a squash/rebase PR can move dev to a main-like tree, but cannot make exact current main and old dev both ancestors. Historical tips remain reachable only on other refs. This needs a new scope and acceptance decision, not just an implementation tweak.
- **Leave dev unchanged:** preserves all current protections and history, but blocks main-based syntax work through dev.
