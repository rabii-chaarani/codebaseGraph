# COD-165 full rebase amendment

Revision 0.3 proposal · Owner: CBG-TREE-01 coordinator · Issue: [COD-165](https://linear.app/codebasegraph/issue/COD-165). This proposal supersedes the non-force delivery and exact-main-tree portions of [revision 0.2](spec.md) only after approval of its full Git SHA. The maintainer's decision reference is the chat instruction “full rebase,” following “i already asked you to rebase dev with main.” The earlier revision and approval remain available in Git history.

## Baseline and requested outcome

Rebase the complete published `dev` first-parent sequence (`466d6faa6153fac24e1f742a39a88af7b662481d`, `4bde8e78552887961d94bffe13c7064c434a701b`, `b4cc893f8c65b9c0a5ec7f5e3b7bb8f2c4793d4f`) from fork point `2f1fe10f6fc5f275f61e4a9bc2d38b4b33a7b5a9` onto current `main` `570d0cd234b8e3d8b3c20e4775965a7ae261b49e`. Keep the old `dev` tip recoverable by immutable remote ref before any branch rewrite. The rebased branch must have `main` as ancestor and retain the three commits' still-valid behavior and rationale in order. Record every omitted or changed hunk; do not label an empty replay as a full implementation of a commit's intent.

The first isolated `git rebase --onto` trial stopped on `466d6fa` with 59 conflicts, primarily storage and runtime files. No conflict resolution was published; the trial was aborted. Directly accepting the old side would reinstate obsolete runtime and storage code, and old `dev` still includes the retired MCP HTTP daemon. Conflicts therefore require an explicit behavior disposition against current `main`, not bulk `ours` or `theirs` selection.

The first old commit changes 119 files (6,479 insertions and 79,916 deletions); 36 source/test files are deleted, including `src/storage/maintenance.rs` and its supporting modules. Current `main` still contains the storage maintenance owner and eight `tests/support/storage_maintenance` files, while old `dev` contains neither. The isolated trial recorded 59 unresolved files and was aborted cleanly. This is a product-contract conflict, not merely a textual Git conflict.

## Scope and constraints

- Reconcile the pre-collector restoration intent of `466d6fa` with the current `main` storage architecture and preservation contract. Retain current supported interfaces, data safety, recovery, platform support, dependency versions and unrelated post-fork changes. Any behavior that cannot be reconciled without changing current contracts is an open architecture decision, not an automatic replay.
- Re-pin the syntax contract/docs from `4bde8e7` to the new baseline; preserve their decision history. Rebase the parser work in `b4cc893` against current parser interfaces and requalify it; no codec, ontology, migration, or release work enters COD-165 by implication.
- Preserve the stdio MCP contract and the retirement of the HTTP daemon. No reintroduced HTTP server, stale endpoint tests, old lockfile or release version.
- The previous alignment candidate and [PR #811](https://github.com/rabii-chaarani/codebaseGraph/pull/811) remain historical evidence. They are not the full-rebase delivery candidate.
- A remote `dev` update will be non-fast-forward. Prepare a separate, bounded protected-branch delivery plan preserving all other rules and required checks; no rule mutation or force update occurs merely because this proposal is committed.

## Requirements and acceptance map

| ID | Requirement / observable scenario | Implementation and verification | Evidence gate |
| --- | --- | --- | --- |
| FR1 / FA1 | Exact old `dev` and `main` refs are preserved; three commits replay in order with `main` as first ancestor. | `git show`, `merge-base --is-ancestor`, commit mapping, remote backup-ref and SHA checks. | Record old/new SHAs and commands on final snapshot. |
| FR2 / FA2 | Every conflict and old hunk receives a current-contract disposition; no silent storage rollback. | Conflict ledger by file and old commit, source/architecture comparison, focused regression tests before fixes. | Review ledger and executed red/green tests. |
| FR3 / FA3 | Current runtime, storage safety and stdio-only MCP behavior remain valid; parser/docs satisfy revised syntax criteria. | Full applicable Linux/native checks, storage and recovery integration, stdio MCP, parser equivalence, audit, policy, packaging. | Exact final SHA, CI run and independent correctness/performance review. |
| FR4 / FA4 | Protected delivery is controlled and reversible. | Back up old remote tip, approved rule transition, reviewed candidate, required checks, compare-and-swap force update, restore rule, post-update CI and ancestry/tree checks. | Ruleset snapshots/digests, approvals, before/after refs, CI and recovery instructions. |

## Open decisions and handoff

Before resolving the 59 storage conflicts, choose the exact storage precedence and allowed behavior changes against current `main`:

1. **Recommended for the syntax-only goal: retain current main storage.** Replay the old commit in sequence, document its obsolete storage hunks as intentionally not carried, and carry forward only compatible non-storage intent. This preserves current storage APIs and tests, but the old pre-collector restoration is historical rather than active behavior on rebased `dev`.
2. **Restore pre-collector storage on rebased dev.** Port the collector removal and related public/runtime changes to current main, with new compatibility, migration, safety, performance and platform acceptance. This carries the old commit's core behavior but broadens COD-165 beyond syntax-only work and removes current 5.2 storage behavior.

The user's full-rebase instruction establishes Git method but does not resolve this product choice. Before remote delivery, approve the exact protected-branch transition and recovery plan. Update the COD-165 Linear record with this revision, affected COD-136/COD-154 dependencies, conflict ledger and results. Obtain independent final and adversarial review on the complete rebased diff. Do not merge another syntax slice or update `dev` while these decisions remain open.
