# D07 decision

The maintainer delegated technical approvals to Engineering Decisions and
ordered reviewed issue PRs to staging with hosted CI required for main.
[COD-159 decision](https://linear.app/codebasegraph/issue/COD-159#comment-a6ff8d80-78b9-4ef4-bd2f-be62ff71d5c0)
records engineering_decisions_d07 approval for R7/A7 only as defined in
[adapters.md](https://github.com/rabii-chaarani/codebaseGraph/blob/dbe164675282426f1069cc98cf17dea84f980614/docs/specs/CBG-TREE-01/adapters.md)
at dbe164675282426f1069cc98cf17dea84f980614, plus src/api/cancel.rs solely
for internal request-scoped token access. Verify propagation and isolation.
Preserve controls, ownership and all stated gates. Any aggregate drift
requires per-file justification. D08 switches unconditionally, D09 removes
selection before promotion. No live changes or release.
