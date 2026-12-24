# COD-163 · Restore the dev dependency audit

Revision 1 · Coordinator owned · [Maintenance](https://linear.app/codebasegraph/issue/COD-163)
prerequisite for [COD-153](https://linear.app/codebasegraph/issue/COD-153)
in [PR 805](https://github.com/rabii-chaarani/codebaseGraph/pull/805).
Source baseline 466d6faa6153fac24e1f742a39a88af7b662481d on dev.
The [failing job](https://github.com/rabii-chaarani/codebaseGraph/actions/runs/51479095664/job/159086973817)
is the failing control. The unchanged source workspace run and targeted
recoveries are recorded in [D01](https://github.com/rabii-chaarani/codebaseGraph/blob/220fbb11aa9dc804ab2f5eef6813ab2cd20dd08b/docs/specs/CBG-TREE-01/baseline.md).

| Requirement and acceptance | Change and observable check |
| --- | --- |
| R1 / A1 | Cargo.lock resolves ammonia 4.1.11 for RUSTSEC-2026-0716, serde_json 1.0.157 for RUSTSEC-2026-0649, 0659 and 0650, and url 2.5.9 for RUSTSEC-2026-0592. The unchanged CI audit passes without new exceptions. |
| R2 / A2 | Permit only required transitive changes to form_urlencoded and foldhash, preserving the cxx resolution. Inspect the diff, registry checksums, minimum Rust versions and locked dependency trees. |
| R3 / A3 | Preserve native and wiki callers and package contents. Run locked workspace tests, formatting, Clippy, packaging and repository quality checks. Record independent review and platform results separately. |

The coordinator owns only Cargo.lock and spec.md, approval.md and
evidence.md in this directory. No manifests, workflows, existing tests,
data formats, live installations or architecture changes. Preserve the D01
contract. Stop on unresolvable versions or unexpected dependency drift.
Revert the isolated lockfile commit to recover the previous resolution
and reopen the gate. Do not release with an unresolved audit.
See [approval](approval.md) and [verification](evidence.md).
