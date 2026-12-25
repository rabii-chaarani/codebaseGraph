# COD-155 · Delegated implementation decision

The maintainer directed the coordinator to obtain engineering approvals
from engineering_decisions. That agent [approved D03](https://linear.app/codebasegraph/issue/COD-155#comment-2d9603a5-fd99-467f-81c3-8b74797d49ed)
at [docs/specs/CBG-TREE-01/codec.md](https://github.com/rabii-chaarani/codebaseGraph/blob/5db2cf003a45048170330952f827ae2ec7b85127/docs/specs/CBG-TREE-01/codec.md),
commit 5db2cf003a45048170330952f827ae2ec7b85127 against dev
b4cc893f8c65b9c0a5ec7f5e3b7bb8f2c4793d4f. This covers R3/A3 only,
including the dependency, provenance boundary, caps and checks in that brief.
No existing test changes, storage integration, merge or release in this decision.

Under the same delegation, engineering_decisions approved the
[D03-only amendment](https://github.com/rabii-chaarani/codebaseGraph/blob/770e23d2575353742fa676020e98a05e6811e426/docs/specs/CBG-TREE-01/codec.md)
at 770e23d2575353742fa676020e98a05e6811e426. This includes only the
specified parser admission reuse and independent review of residual
file-level AST findings. Keep all length checks, unchanged settings
and tests, both-entry collision coverage and unfiltered evidence.

Engineering_decisions approved the expanded COD-155 product scope pinned at
[b6b9a0bf3c5cc20a33789f67fc35c6c77ceed812](https://github.com/rabii-chaarani/codebaseGraph/blob/b6b9a0bf3c5cc20a33789f67fc35c6c77ceed812/docs/specs/CBG-TREE-01/codec-window-proposal.md)
under the maintainer's delegated authority. The private source module
supersedes a workspace Cargo patch. The agent required std-enabled behavior
under --no-default-features, generic and CPU dispatch checks, encoder byte
parity, a packaged downstream consumer, independent review and the existing
platform final-review gate. No release or merge was approved by this record.
