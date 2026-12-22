# CBG-DISK-03 · Exclude the generated WAT parser from this repository's graph

| Proposal | Revision 0.1 · 22 December 2026 |
| --- | --- |
| Canonical path | `docs/specs/CBG-DISK-03/spec.md` |
| Source baseline | [main at 39ecad3e](https://github.com/rabii-chaarani/codebaseGraph/tree/39ecad3eea8b028c2578aea58c63df0eb49b6b33) · 5.2.0 |
| Authority | Scryer documentation change `chg-6bnpdz` · Source Scanner `node-112`, Materialization API `node-56`, Graph Store `node-88` |
| Decision and closure | Repository maintainer. Proposal only. Record the Linear link, exact revision and human decision separately. Implementation, qualification and closure remain open. |

## Outcome and evidence

When developers index CodebaseGraph itself, omit the generated C parser from graph search and navigation. Keep the compiler input and support for WebAssembly Text (WAT) files intact. Anyone using this repository's default rules loses graph navigation inside that one generated file.

The [generated file](../../../vendor/tree-sitter-wat/src/parser.c) is 1,774,866 source bytes. In the observed Mac generation `82507-1797888710626746000-1`, it accounted for 356,576 raw node rows, 769,540 raw edge rows and 812,589,052 v2 payload bytes. The level 3 trial produced 83,112,356 bytes for the same partition. These are alternative baselines. Do not add the full uncompressed saving to the cache-compression saving. Database savings require a rebuild measurement.

## Contract

Use the existing [source selection](../../../src/source_selection/file.rs), [ignore reader](../../../src/api/materialization/request/ignore.rs) and [watch filter](../../../src/api/refresh/filter/selection.rs). Retain [freshness and recovery](../../../knowledge/architecture/graph-freshness-recovery.md), [storage lifecycle](../../../knowledge/architecture/graph-storage-lifecycle.md) and the selection boundary in [COD-111 R05](../COD-111/spec.md).

| Requirement | Observable behaviour |
| --- | --- |
| D03-R1 | Add only the literal repository-relative path `vendor/tree-sitter-wat/src/parser.c` to this repository's tracked root `.codebaseGraphignore`. Preserve any other rules. Keep scanner.c, headers, other parsers, ordinary C, documentation, tests and WAT files subject to their existing rules. |
| D03-R2 | Planning, full builds, incremental reconciliation and watched refresh agree on the excluded path. After successful publication there are no source rows, syntax captures, search documents or active cache references owned by that path. Preserve legitimate mentions in other files. Editing the excluded file alone must not introduce graph work or content for it. |
| D03-R3 | Preserve Git tracking, [native compilation](../../../build.rs), package contents, [WAT parser binding](../../../src/parser/wat.rs) and [language profile](../../../src/profiles/systems.rs). Do not change global defaults, installer templates, other repositories, CLI semantics or local runtime configuration. |
| D03-R4 | Remove only this rule to restore eligibility under the remaining rules. Use normal publication and lease-aware maintenance for both directions. Measure coverage, active cache, database and search bytes against otherwise identical controls. |

## Failure and recovery

The [build digest](../../../src/protocol/request/digest.rs) includes ignore patterns. A rule change can require a complete candidate. Check space before applying it to a watched checkout. A read error, failed build or cancellation must leave the previous generation readable. Report pending freshness under the existing contract. Retry through normal reconciliation. Never remove source, active artifacts or an old reader's generation by hand.

## Acceptance and verification

| Criterion | Requirement and Scryer claim | Given / when / then and method |
| --- | --- | --- |
| D03-A1 | D03-R1, R2 · resp-126, resp-127, resp-e45rc5 | Freeze an input where the target is selected. Compare plans with and without the rule. The selected-path difference must be exactly the literal target. Verify another parser.c, the sibling scanner, ordinary C and WAT fixtures remain eligible. If already excluded, expect no further loss. |
| D03-A2 | D03-R2 · resp-72, resp-238 | Publish from an existing graph and compare with a clean build under the same rule. Check source ownership in the manifest, queries, search and syntax. Edit only the target, then a neighbouring file, and verify both manual and watched outcomes. |
| D03-A3 | D03-R3 · resp-126 | Build the product and inspect the package. Compile the vendored parser and scanner, then parse a WAT sample and assert expected graph facts. Verify a second repository with the same relative path remains unaffected. |
| D03-A4 | D03-R4 · resp-108, resp-109, resp-233 | Hold a reader, interrupt reconciliation, retry, release the reader and observe cleanup. Compare allocated and logical bytes by category after publication and maintenance. Remove the rule and verify restored coverage after successful refresh. |

## Validation and handoff

The explicit path matches one of 6,435 active manifest entries. A set comparison leaves 6,434 for that frozen input. The graph query counted 252,016 syntax captures at that path. This evidence checks scope only. The control has no tracked root ignore file at the baseline. Recheck other rules at implementation time.

The proposed decision applies the rule to all checkouts of this repository. A workstation-only exclusion would preserve teammates' coverage but leave the cost in their graphs. The two scopes require separate decisions. No scanner code change is proposed. Confirm the chosen scope, baseline and execution brief before editing an ignore file. Require D03-A1–A4, independent review and applicable platform evidence before closure. No exclusion has been applied.
