# CBG-DISK-03 · Backlog validation

On 22 December 2026 the maintainer validated [revision 0.1](https://github.com/rabii-chaarani/codebaseGraph/blob/bab584e46d1a06d6a59f3210a476b984503c0d09/docs/specs/CBG-DISK-03/spec.md) for the [COD-150 Maintenance backlog issue](https://linear.app/codebasegraph/issue/COD-150).

| Record | Value |
| --- | --- |
| Canonical path | `docs/specs/CBG-DISK-03/spec.md` |
| Approved Git revision | `bab584e46d1a06d6a59f3210a476b984503c0d09` |
| File SHA-256 | `606f57b6ccd26ebdf8b90f374081d37272f3f33435fc6f6b7592f11ca465d0d7` |
| User decision | “Validate the repository-wide exclusion spec” · Codex conversation of 22 December 2026, `call_86a20821d6c743b3a4451117756350fe`, item 0 |
| Scope | Exclude exactly `vendor/tree-sitter-wat/src/parser.c` from this repository’s graph in every checkout while preserving WAT parsing, compilation and packaging. |
| Architecture | Scryer `chg-6bnpdz` covers specification work only. |

The specification check matched every requirement to acceptance criteria, checked the source and contract links against baseline `39ecad3eea8b028c2578aea58c63df0eb49b6b33` and verified the remote specification revision. The active manifest contained one match among 6,435 entries. The scanner and native build inputs remain unchanged.

The claim references use the committed model. Preserve [COD-111](https://linear.app/codebasegraph/issue/COD-111) source-root boundaries and reconcile any change to watched refresh policy before implementation. The coverage trade-off applies only to this repository.

This decision covers the specification and backlog entry only. The maintainer retains approval and closure authority. Implementation, independent verification, platform qualification and release remain separate decisions.
