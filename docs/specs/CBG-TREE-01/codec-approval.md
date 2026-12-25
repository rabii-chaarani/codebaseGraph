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

Engineering_decisions approved the COD-155-only vendor quality disposition
in [codec-window-proposal.md](codec-window-proposal.md) at full committed SHA
`b0414053b602bb0a70f1ab137520eea882890683`. This accepts only the 13
listed inherited AST length increases as exact upper bounds within
`vendor/zstd-native-0.1.2/src`, the 20 named file-local
`clippy::non_minimal_cfg` attributes, and the private module declaration's
scoped `dead_code, unused_imports` allowance. It permits the 18 upstream
standalone examples to remain readable as text in this private module,
provided equivalent executable coverage and the product doctest gate run.
The agent verified the unfiltered report hashes and finding mapping. Product
length rules, strict Clippy, independent review and final-snapshot evidence
remain binding. The `#[rustfmt::skip]` declaration is covered by the earlier
approved private-source provenance at `b6b9a0bf3c5cc20a33789f67fc35c6c77ceed812`;
the final reviewer must verify that the imported source remains attributable
to the exact upstream archive. This decision grants no D04, storage, main or
release exception.

Engineering_decisions approved the hosted Rust 1.100.0 Clippy compatibility
correction in the final section of [codec-window-proposal.md](codec-window-proposal.md)
at full committed SHA `64f4ea219600706a766dfed752786d7fbeaffab0`.
This covers only the two-statement iterator rewrite in
`vendor/zstd-native-0.1.2/src/dict.rs` and its approval/evidence update.
The three repeat offsets remain read and validated in order; no new lint
allowance, CI setting or format change is approved. Hosted Clippy, dictionary
tests, relevant workspace and package checks, and exact-head focused review
must pass before merge. D04, main and release remain outside this decision.
