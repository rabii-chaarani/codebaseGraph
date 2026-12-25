# COD-165 evidence

Status: candidate prepared; remote `dev` integration blocked by branch rules.

| Check | Observation |
| --- | --- |
| Repository and branch tips | `rabii-chaarani/codebaseGraph`; `main` `39ecad3eea8b028c2578aea58c63df0eb49b6b33`, tree `f117e2a24321911264935e3f7befcef6cfdf102c`; old `dev` `b4cc893f8c65b9c0a5ec7f5e3b7bb8f2c4793d4f`; fork `2f1fe10f6fc5f275f61e4a9bc2d38b4b33a7b5a9`. |
| Direct merge feasibility | `git merge-tree --write-tree --name-only main dev` reports 61 conflicts; diff between tips touches 6,253 files. A direct conflict resolution would mix the retired HTTP path and old restoration into the current release. |
| Published candidate | `codex/cod-165-tree-candidate` at `0fe4ec42bf4e8c0443d3f88d13ed7024561c1d95`; parents are exact `main` then exact old `dev`; its tree is `f117e2a24321911264935e3f7befcef6cfdf102c`, byte-identical to `main`. Both ancestor checks passed. This is a candidate ref, not an update to `dev`. |
| Retired HTTP path | `main` has neither `src/adapters/mcp/http.rs` nor `tests/http_daemon_process.rs`; old `dev` has both. The candidate has the exact `main` tree, so neither is present there. |
| Protected branch | `gh api repos/rabii-chaarani/codebaseGraph/rules/branches/dev` returned ruleset `26100127` with `required_linear_history`, `pull_request`, `non_fast_forward`, code quality and required checks. A two-parent integration cannot satisfy linear history. No bypass or force operation was attempted. |
| Initial local baseline attempt | `CARGO_TARGET_DIR=/workspace/codebaseGraph/target CARGO_INCREMENTAL=0 RUST_TEST_THREADS=1 cargo test --workspace --locked` stopped in compilation when the shared disk filled. Linker bus error and temp-dir ENOSPC are recorded in `/tmp/cod165-main-baseline.log`. Only the disposable 9.3 GB Cargo target directory from the paused COD-155 worktree was removed; source, Git history and logs were retained. A retry with two build jobs is running and will be recorded separately. |

No baseline test result is yet claimed. Independent review, draft PR and remote `dev` acceptance remain open. COD-155 and COD-164's prior baseline-specific evidence is historical only.
