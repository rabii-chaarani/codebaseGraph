# COD-165 · Align 6.0 development with main

Revision 0.1 · Status: proposed · Owner: CBG-TREE-01 coordinator · Issue: [COD-165](https://linear.app/codebasegraph/issue/COD-165) under [COD-152](https://linear.app/codebasegraph/issue/COD-152).

## Identity and decision context

The maintainer directed that active work base on `main` and that `dev` itself base on `main` in this Codex conversation. The exact release baseline is `main` `39ecad3eea8b028c2578aea58c63df0eb49b6b33` (5.2.0). The current `dev` is `b4cc893f8c65b9c0a5ec7f5e3b7bb8f2c4793d4f` (4.2.1), forked at `2f1fe10f6fc5f275f61e4a9bc2d38b4b33a7b5a9`. Its first-parent changes are the pre-collector restoration `466d6fa`, CBG-TREE-01 contract `4bde8e7`, and parser `b4cc893`. A direct merge of the two tips reports 61 conflicts; comparing their tips changes 6,253 files. The 5.2.0 release retired the HTTP daemon, while the restored `dev` tree reintroduced it.

The original [CBG-TREE-01 contract](https://github.com/rabii-chaarani/codebaseGraph/blob/4bde8e7/docs/specs/CBG-TREE-01/spec.md) and [execution brief](https://github.com/rabii-chaarani/codebaseGraph/blob/4bde8e7/docs/specs/CBG-TREE-01/execution.md) pin the older `dev` baseline. Their product goal and syntax requirements are historical input, but their base-specific implementation approval does not authorize a port. [COD-155 PR #808](https://github.com/rabii-chaarani/codebaseGraph/pull/808) and [COD-164](https://linear.app/codebasegraph/issue/COD-164) remain frozen. COD-164's daemon-era trace is not to be ported; any defect on the current stdio path needs a separate reproduction and decision.

## Outcome and scope

Make the current 5.2.0 `main` product tree the starting tree of `dev` without rewriting or losing either branch's history. Preserve the retired HTTP daemon state and 5.2.0 stdio-only MCP contract. Re-pin and requalify the CBG-TREE-01 contract and parser against this tree in subsequent, separate slices before porting the codec. This issue delivers the branch alignment and evidence only; it does not implement parser, codec, storage, migration or release behavior.

Recommended history operation: create a candidate from exact `main`, verify that its tree equals `main`, then make a two-parent alignment commit with `main` as first parent and the exact old `dev` as second parent, retaining the `main` tree. This deliberately records the older `dev` commits as history while excluding their restored product tree. Review the full `dev`-to-candidate diff and run all required checks on the final candidate. Integrate only through a reviewed PR and a non-force update that makes both old tips ancestors. Preserve immutable old tip SHAs and the PR #808 source branch. If GitHub branch rules cannot accept the non-force operation, stop without force-pushing or bypassing protection.

## Requirements and acceptance

| ID | Requirement | Observable acceptance and evidence |
| --- | --- | --- |
| R1 / A1 | Bind exact repository, tips, parent order and product tree. | The final commit has `39ecad3` and `b4cc893` as parents; its tree hash equals `39ecad3` and includes neither `src/adapters/mcp/http.rs` nor `tests/http_daemon_process.rs`. `git merge-base --is-ancestor` succeeds for both tips. Record executed commands and hashes. |
| R2 / A2 | Preserve main's behavior and packaging while moving the development base. | Compare the candidate tree byte-for-byte with main. Run the existing main baseline and final applicable checks, including stdio MCP, storage/recovery, Windows/macOS/Linux CI, audit, formatting, Clippy, tests and package checks. Record every failure and unavailable check. No test, CI selection or product file is altered by this issue. |
| R3 / A3 | Preserve history, PR review and recovery. | Review the full old-dev-to-candidate diff and independent adversarial review. Preserve the exact old dev and COD-155 commits/links. Close or supersede the stale PR only after the alignment path is reviewable. Merge through branch protection without force/reset; verify remote `dev` ancestry, tree and CI after delivery. If blocked, leave branches unchanged and record the gate. |
| R4 / A4 | Rebind downstream work explicitly. | Mark old D01/D02/COD-155 approvals and COD-164 diagnostics as baseline-specific. Link new main-based contract/parser work and block COD-155 until requalification. Do not claim the old test evidence qualifies the new base. |

## Compatibility, ownership and failure behavior

This alignment does not touch user stores, data formats, installations, runtime files, public APIs or releases. The `main` tree owns current implementation, defaults, errors and stdio transport. Historical `dev` commits remain reachable for audit and recovery; their product source is not deployed by the alignment commit. Preserve `main`'s Rust 1.90 MSRV and lockfile. A failed check, nonmatching tree, changed parent order, lost history, or blocked PR leaves remote `dev` unchanged. No force push, branch deletion, bypass, or direct release promotion is authorized.

## Handoff

Commit this reviewable spec alone, link the full revision SHA and exact scope to a separate engineering_decisions approval record, then perform the main baseline checks. The approved alignment implementation and final evidence must be reviewed independently. CBG-TREE-01 A1/A2 must be repinned and qualified on the resulting dev base before COD-155 resumes. No syntax-only aggregate acceptance or release is implied.
