# Delivery brief · CBG-TREE-01

[Contract](spec.md) · [Parent](https://linear.app/codebasegraph/issue/COD-152) · [Historical dev decision](https://github.com/rabii-chaarani/codebaseGraph/blob/4bde8e78552887961d94bffe13c7064c434a701b/docs/specs/CBG-TREE-01/approval.md)

Revision 1.1 proposal. The exact source and PR target are
[main at 570d0cd234b8e3d8b3c20e4775965a7ae261b49e](https://github.com/rabii-chaarani/codebaseGraph/tree/570d0cd234b8e3d8b3c20e4775965a7ae261b49e),
version 5.2.0 with the COD-166 ammonia patch and Rust 1.90 MSRV.
The maintainer selected reviewed delivery of the AST-only implementation
directly to main after clarifying that this implementation, not old dev storage,
supersedes main's ontology-backed search. Do not rebase or force-update dev.
The old-dev contract at 70048a8, parser merge b4cc893 and unmerged codec
[PR #808](https://github.com/rabii-chaarani/codebaseGraph/pull/808) are source
and evidence for porting, not qualification on current main. COD-165 and draft
[PR #811](https://github.com/rabii-chaarani/codebaseGraph/pull/811) are
superseded historical work; preserve their refs and links. Recheck the main
baseline before each slice and repin material drift. No release or installation
is authorized by this brief.

## Architecture

The scanner owns configuration, exclusions, source identity and confinement.
Parser profiles own grammar selection. The parser emits a flat named tree
and diagnostics. The codec consumes that value without transport or lifecycle
dependencies. Storage owns immutable bytes, receipts, generation decisions
and recovery. Current-main storage and collector remain in force until their
authorized retirement slice. Search and navigation use snapshot access. Pattern execution
uses verified source and the native grammar. Neither reader may publish.
The Rust facade owns validation, bounds, errors and presentation contracts.
CLI, MCP, optional wiki context and hooks adapt the same contract. The
watcher owns refresh. Preserve stdio-only MCP; the retired HTTP daemon and its
tests do not return. Keep independent deployment and packaging checks.

## Delivery and ownership

The coordinator owns D01, with write scope limited to spec.md, approval.md,
execution.md, tests.md, baseline.md and measure.py in this directory. No application,
test, workflow, version or dependency change. Review only this diff and
reproduce the main baseline from a clean worktree. A separate implementation
brief on each subsequent revision binds exact paths, owners, tests and
verification to that revision. Hold downstream promotion until prerequisites
are integrated. Do not import the old dev tree or pre-collector storage commit
as a unit. One reviewed PR at a time to main. No release implied.

| Slice | Gate | Prerequisites | Owner and output |
| --- | --- | --- | --- |
| [COD-153](https://linear.app/codebasegraph/issue/COD-153) | A1 | exact main | Coordinator, pinned contract and measured controls |
| [COD-154](https://linear.app/codebasegraph/issue/COD-154) | A2 | D01 | Parser and profiles, iterative grammar traversal |
| [COD-155](https://linear.app/codebasegraph/issue/COD-155) | A3 | D02 | Artifact codec, deterministic bounded frames |
| [COD-156](https://linear.app/codebasegraph/issue/COD-156) | A4 | D03 | Generation and execution owners, immutable indexes |
| [COD-157](https://linear.app/codebasegraph/issue/COD-157) | A5 | D04 | Graph read owner, structural navigation |
| [COD-158](https://linear.app/codebasegraph/issue/COD-158) | A6 | D04 | Parser query owner and read session, native patterns |
| [COD-159](https://linear.app/codebasegraph/issue/COD-159) | A7 | D05, D06 | API contracts, CLI, MCP, hooks and wiki adapters |
| [COD-160](https://linear.app/codebasegraph/issue/COD-160) | A8 | D07 | Storage, startup, refresh and authorized retirement |
| [COD-161](https://linear.app/codebasegraph/issue/COD-161) | A9 | D08 | Workspace, package and dependency owners, remove old paths |
| [COD-162](https://linear.app/codebasegraph/issue/COD-162) | A10 | D09 | Independent platform and benchmark qualification; no release |

## Source and compatibility disposition

Current main owns runtime behavior until an approved slice replaces it. Keep
its stdio SDK, bounded coordinated reads, refresh recovery, Direct lock modes,
native platform checks and required CI. The old dev parser and codec are
candidate source to port, with fresh tests and review. The old pre-collector
storage restoration is outside the AST-only search implementation. The
ontology, database materialization and semantic impact surface retire only
under D08/D09 after the new tree store and adapters qualify. Unsupported
semantic/Cypher requests must then fail explicitly. Preserve store identity,
leases, publication and recovery during replacement; no read-triggered
migration or live-store write follows from this brief.

PRs #801–804 remain independent. Evaluate their frame and write-failure
lessons against each owning slice. No change to those PRs, unrelated C4 work,
local installations or active graphs is authorized by D01.

## Evidence policy

Each slice starts from its unchanged suite. Add tests and demonstrate
the expected failure before product edits. Require formatting, workspace
Clippy including unused and unreachable code, AST metrics with no edited
findings, repository jscpd, dead path and caller review, independent
verification and a fresh adversarial review on the final revision.
Attach actual commands, results, failure logs, limits and reviewed hashes.
Keep [existing tests](tests.md) intact until their specific changed
expectations have explicit user authorization. Do not silently omit
failing tests or weaken an existing check. Replacing a retired behavior needs
equivalent assertions at the owning boundary. The maintainer retains closure.
