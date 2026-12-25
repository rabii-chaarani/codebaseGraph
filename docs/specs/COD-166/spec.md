# COD-166 · Patch ammonia on main

Revision 0.1 · Status: proposed · Owner: dependency/lockfile owner · [Linear COD-166](https://linear.app/codebasegraph/issue/COD-166). Repository: `rabii-chaarani/codebaseGraph`. Base and PR target: `main` `39ecad3eea8b028c2578aea58c63df0eb49b6b33` (5.2.0). This independent prerequisite blocks [COD-165](https://linear.app/codebasegraph/issue/COD-165).

## Problem and desired outcome

The 5.2.0 `main` lockfile pins `ammonia` 4.1.9. [RUSTSEC-2026-0716](https://rustsec.org/advisories/RUSTSEC-2026-0716.html), reported 2026-12-22 and issued 2026-12-23, describes incorrect namespace handling on the `set` tag leading to XSS. The mandatory `cargo audit` job in [COD-165 run 51752574351](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/51752574351/job/159988647775) failed on this exact dependency while all product files matched `main`. The previous successful main CI run preceded the advisory. The desired outcome is a passing, unignored audit on the current release baseline, using the compatible 4.1.11 security backport without changing the declared dependency range or application behavior.

Old `dev` already locks 4.1.11; commit `939c771b24b2f6ff602903ddcdcd664c4a653cf5` on an unrelated [COD-148 branch](https://github.com/rabii-chaarani/codebaseGraph/commit/939c771b24b2f6ff602903ddcdcd664c4a653cf5) supplies a two-line lockfile reference. That branch's other changes and the completed dev-specific COD-163 approval are not part of this main fix.

## Authority, scope and constraints

The maintainer directed active work to base on `main`, one reviewed PR at a time, and delegated technical implementation decisions to engineering_decisions. A separate exact-revision approval is required before source edits. Proposed implementation write scope is **only `Cargo.lock`**, changing `ammonia` from 4.1.9 to 4.1.11 and its registry checksum as resolved by Cargo. Documentation is confined to `docs/specs/COD-166/`. No `Cargo.toml`, application source, test source, workflow, audit ignore, branch protection, version, publication or store change is in scope. Do not merge the unrelated COD-148 branch. Target `main` as the user directed; the prior dev-first feature rule does not apply to this security fix on the current release line.

## Requirements and acceptance

| ID | Requirement | Observable acceptance | Owner and executed evidence |
| --- | --- | --- | --- |
| S-R1 / S-A1 | Resolve the advisory to a compatible patched backport. | Locked `ammonia` is exactly 4.1.11 with the registry checksum; no other package or manifest changes. `cargo update --locked` resolution or an equivalent exact patch, `git diff --check`, and lockfile review. | `Cargo.lock`; red hosted audit above, green final-head audit pending in [evidence](evidence.md). |
| S-R2 / S-A2 | Preserve behavior and dependency graph except the security backport. | `cargo tree -i ammonia --locked` confirms the consumer; relevant build/test, fmt, Clippy, package and native checks run on the final PR SHA. Compare lockfiles for all other package identities/checksums. | Existing CI and independent review; exact commands, failures and limitations in [evidence](evidence.md). |
| S-R3 / S-A3 | Retain the audit gate and safe failure behavior. | No new ignore or waiver; `cargo audit --ignore RUSTSEC-2026-0009` passes on final lockfile, and the hosted required check passes. If resolution or checks fail, PR remains unmerged and main is unchanged. | Existing audit policy and hosted final-head check. |

## Compatibility, ownership and recovery

`ammonia` is transitively used by the existing code; application sanitization calls and public output contracts stay in their current owners. The compatible patch does not change configuration, data format, permissions, on-disk ownership, runtime error mapping, migration or release version. Cargo's locked registry metadata is authoritative. A failed update or incompatible graph is recovered by reverting this one lockfile patch before merge. The live installation and `main` tip remain untouched until review and required checks pass.

## Execution and handoff

Commit and publish this spec alone, obtain an engineering_decisions approval record with this exact Git SHA, then apply the two-field lockfile fix. Use the failed hosted audit as the red regression and run the unchanged existing checks on the green candidate. Record the exact final commit, lockfile comparison, environment, test outputs and limitations. Obtain fresh independent and adversarial reviews, fix confirmed defects, push one PR to `main`, and merge only after required checks and review pass under the maintainer's standing instruction. Link the PR and evidence to COD-166. COD-165 must then re-pin its old-main candidate to the new main SHA; its CI-policy and branch-protection gates remain separate.
