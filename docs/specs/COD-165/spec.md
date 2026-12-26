# COD-165 · Align 6.0 development with main

The maintainer selected a full rebase in a later chat decision. [Revision 0.3 full-rebase amendment](full-rebase-amendment.md) is proposed and replaces the ancestry, tree and delivery method below only after approval of its committed revision. The revision 0.2 evidence and approval remain historical until then.

Revision 0.2 · Status: proposed for refreshed baseline and CI policy scope · Owner: CBG-TREE-01 coordinator · Issue: [COD-165](https://linear.app/codebasegraph/issue/COD-165) under [COD-152](https://linear.app/codebasegraph/issue/COD-152).

Revision 0.1 and its [approval](approval.md) remain historical. They bind the earlier main SHA and do not approve this revision.

## Identity and decision context

The maintainer directed that active work and `dev` base on `main`. The exact current main baseline is `570d0cd234b8e3d8b3c20e4775965a7ae261b49e` (5.2.0 plus the COD-166 ammonia lockfile patch, [PR #810](https://github.com/rabii-chaarani/codebaseGraph/pull/810)). Its parent `39ecad3eea8b028c2578aea58c63df0eb49b6b33` was the earlier 5.2.0 baseline. Current `dev` is `b4cc893f8c65b9c0a5ec7f5e3b7bb8f2c4793d4f` (4.2.1), forked at `2f1fe10f6fc5f275f61e4a9bc2d38b4b33a7b5a9`. Its first-parent changes are the pre-collector restoration `466d6fa`, CBG-TREE-01 contract `4bde8e7`, and parser `b4cc893`. A direct merge of the old tips reports 61 conflicts and comparing their trees changes 6,253 files. Main retired the HTTP daemon; old dev reintroduced it.

The original [CBG-TREE-01 contract](https://github.com/rabii-chaarani/codebaseGraph/blob/4bde8e7/docs/specs/CBG-TREE-01/spec.md) and [execution brief](https://github.com/rabii-chaarani/codebaseGraph/blob/4bde8e7/docs/specs/CBG-TREE-01/execution.md) pin old dev. Their syntax goal remains historical input, but their implementation approval does not authorize a port. [COD-155 PR #808](https://github.com/rabii-chaarani/codebaseGraph/pull/808) was closed unmerged; its source remains preserved. [COD-164](https://linear.app/codebasegraph/issue/COD-164)'s HTTP-era trace is not to be ported without a new stdio reproduction. [COD-165 PR #809](https://github.com/rabii-chaarani/codebaseGraph/pull/809) was closed unmerged after its obsolete-base and CI failures; its exact candidate remains preserved as evidence.

## Desired outcome and scope

Make the current main product tree the starting tree of dev while preserving both published tips as ancestry. Preserve main's retired HTTP daemon and stdio-only MCP contract. Re-pin and requalify the syntax contract and parser separately before porting the codec. This issue delivers branch alignment and the narrowly scoped CI admission needed to verify it. It does not implement parser, codec, storage, migration, or release behavior.

Construct a candidate from exact `570d0cd`. First make a two-parent alignment commit with current main as first parent and exact old dev as second parent, retaining main's exact tree. Then add only the three CI files permitted by the [revised CI amendment](ci-amendment.md). Keep the pure alignment commit as an immutable control. Review the complete old-dev-to-candidate diff and run all required checks on the final candidate. Integrate only through a reviewed PR and non-force update that makes both old tips ancestors. A blocked check or branch rule leaves remote dev unchanged.

## Requirements and acceptance

| ID | Requirement | Observable scenario and evidence |
| --- | --- | --- |
| R1 / A1 | Bind repository, tips, ancestry and product tree. | The pure alignment commit has `570d0cd` first parent and `b4cc893` second parent, and its tree hash equals `570d0cd`. The final candidate descends from it. Both old tips are ancestors. Neither `src/adapters/mcp/http.rs` nor `tests/http_daemon_process.rs` exists. Record executed SHA and tree checks. |
| R2 / A2 | Preserve main behavior and packaging. | Compare the pure alignment tree byte-for-byte with refreshed main. Compare the final candidate against main: only the three CI files in the revised amendment may differ. Run main baseline and final applicable checks including stdio MCP, storage/recovery, Linux/macOS/Windows CI, audit, formatting, Clippy, tests, packaging and repository policy. Record failures and unavailable checks. No runtime product file, required job, native matrix or release control changes. |
| R3 / A3 | Preserve history, PR review and recovery. | Review the full old-dev-to-candidate diff and obtain independent final and adversarial review. Preserve old dev and COD-155 refs/links. Merge through branch protection without force/reset; verify remote dev ancestry, tree and CI afterward. If blocked, keep remote branches unchanged and record the gate. |
| R4 / A4 | Rebind downstream work. | Treat old D01/D02/COD-155 approvals and COD-164 diagnostics as baseline-specific. Link new main-based contract/parser work and block COD-155 until requalification. Do not use old test evidence as qualification of the new base. |

## Boundaries, compatibility and recovery

Main owns current runtime implementation, defaults, errors and stdio transport. This alignment does not touch user stores, formats, installations, runtime files, public APIs or releases. Preserve Rust 1.90 MSRV and the COD-166-patched lockfile. The only final-tree differences from main are the dev PR trigger, the canonical policy allowlist for exactly main and dev, and its behavior test; see the CI amendment. Push remains main-only, and unknown PR bases and privileged events remain rejected.

The active dev ruleset requires linear history, while R1 and R3 require a two-parent ancestry commit. Squash or rebase would lose that ancestry. A one-time dev-only linear-history exception, with all other protections continuously enforced and the rule restored after verified integration, needs a separate maintainer policy decision. A permanent exemption is outside scope. No force push, branch deletion, bypass, or direct release promotion is approved by this revision.

## Handoff

Commit this revised spec and amendment before dependent coding and link the full revision SHA to a separate engineering_decisions approval for the exact refreshed scope. Execute baseline checks, red/green policy tests, hosted CI and independent reviews. A passing candidate is not merge authority while the linear-history decision is open. CBG-TREE-01 A1/A2 must be requalified on resulting dev before COD-155 resumes. No aggregate syntax acceptance or release is implied.
