# Delivery brief · CBG-TREE-01

[Contract](spec.md) · [Parent](https://linear.app/codebasegraph/issue/COD-152) · [Decision](approval.md)

The 6.0 development line starts at
[466d6faa6153fac24e1f742a39a88af7b662481d](https://github.com/rabii-chaarani/codebaseGraph/tree/466d6faa6153fac24e1f742a39a88af7b662481d)
on dev, version 4.2.1. Preserve the [approved restoration](../CBG-RESTORE-01/approval.md)
and [platform contract](../CBG-PLAT-01/spec.md). Compare against the
[5.2.0 release](https://github.com/rabii-chaarani/codebaseGraph/tree/39ecad3eea8b028c2578aea58c63df0eb49b6b33)
without merging diverged histories. The available discovery graph describes
a different checkout. Confirm owners and dependencies at each pinned commit.

## Architecture

The scanner owns configuration, exclusions, source identity and confinement.
Parser profiles own grammar selection. The parser emits a flat named tree
and diagnostics. The codec consumes that value without transport or lifecycle
dependencies. Storage owns immutable bytes, receipts, generation decisions
and recovery. Search and navigation use snapshot access. Pattern execution
uses verified source and the native grammar. Neither reader may publish.
The Rust facade owns validation, bounds, errors and presentation contracts.
CLI, MCP, optional wiki context and hooks adapt the same contract. The
watcher owns refresh. Keep independent deployment and packaging checks.

## Delivery and ownership

The coordinator owns D01, with write scope limited to spec.md, approval.md,
execution.md, tests.md and baseline.md in this directory. No application,
test, workflow, version or dependency change. Review only this diff and
reproduce the baseline from a clean worktree. A separate implementation
brief on each subsequent revision binds exact paths, owners, tests and
verification to that revision. Hold downstream promotion until prerequisites
are integrated. One reviewed PR at a time. No merge or release implied.

| Slice | Gate | Prerequisites | Owner and output |
| --- | --- | --- | --- |
| [COD-153](https://linear.app/codebasegraph/issue/COD-153) | A1 | dev | Coordinator, pinned contract and measured controls |
| [COD-154](https://linear.app/codebasegraph/issue/COD-154) | A2 | D01 | Parser and profiles, iterative grammar traversal |
| [COD-155](https://linear.app/codebasegraph/issue/COD-155) | A3 | D02 | Artifact codec, deterministic bounded frames |
| [COD-156](https://linear.app/codebasegraph/issue/COD-156) | A4 | D03 | Generation and execution owners, immutable indexes |
| [COD-157](https://linear.app/codebasegraph/issue/COD-157) | A5 | D04 | Graph read owner, structural navigation |
| [COD-158](https://linear.app/codebasegraph/issue/COD-158) | A6 | D04 | Parser query owner and read session, native patterns |
| [COD-159](https://linear.app/codebasegraph/issue/COD-159) | A7 | D05, D06 | API contracts, CLI, MCP, hooks and wiki adapters |
| [COD-160](https://linear.app/codebasegraph/issue/COD-160) | A8 | D07 | Storage, startup, refresh and authorized retirement |
| [COD-161](https://linear.app/codebasegraph/issue/COD-161) | A9 | D08 | Workspace, package and dependency owners, remove old paths |
| [COD-162](https://linear.app/codebasegraph/issue/COD-162) | A10 | D09 | Independent platform qualification, release evidence |

## Divergence from main

| Source commits on main after the fork | Disposition |
| --- | --- |
| 53c8555, c678450, 90e2ab6 | Release and dependency work recorded by restoration. Retain the actual dev resolution. |
| 0d9c29d, 862f682, 27d7535, d39f972 | Carry over relevant quality and deduplication constraints. Do not replace restored modules with the collector. |
| b9f2f52 | Keep the official SDK and stdio-only contract for D07. Do not revive HTTP clients or modes in 6.0. |
| f67a4df | Preserve bounded coordinated reads and publication ordering. Test cancellation and queued writers. |
| b6436ed, d2e9992 | Exercise refresh regression cases and retry on busy writer. Keep recovery within the restored lifecycle. |
| f5551b6, 2e3c37b | Preserve actual reader lock mode, lock error distinctions and native isolation in D04 and D08. |
| 7b820ec | Retain independently required checks and shard coverage. No CI policy change here. |
| 152bc5c | Semantic impact is retired by R7. Do not carry that tool into the new schema. |
| 21ca140, 147b415, 97fb725, e289936, 38cf2b5, 80afe82, 92f8546, 9754423, d36d702, 39ecad3 | Historical release points, not a chain of patches to replay. Test upgrades from the two named baselines. |

PRs #801–804 remain independent. Evaluate the frame and write-failure
lessons from #801 and #804 without importing collector calls. #802's graph
index changes are superseded by the planned removal. Keep #803's literal
ignore rule independent from support for the WAT grammar. No change to
those PRs, unrelated C4 work, local installations or active graphs.

## Evidence policy

Each slice starts from its unchanged suite. Add tests and demonstrate
the expected failure before product edits. Require formatting, workspace
Clippy including unused and unreachable code, AST metrics with no edited
findings, repository jscpd, dead path and caller review, independent
verification and a fresh adversarial review on the final revision.
Attach actual commands, results, failure logs, limits and reviewed hashes.
Keep [existing tests](tests.md) intact until their specific changed
expectations have explicit user authorization. Do not silently omit
failing tests or weaken an existing check. The maintainer retains closure.
