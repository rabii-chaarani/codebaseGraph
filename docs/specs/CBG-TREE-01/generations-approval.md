# COD-156 · Engineering Decisions

The maintainer delegated engineering decisions and directed reviewed staging
merges with hosted CI required at main promotion. Under that delegation,
engineering_decisions_d04 (gpt-6.3-astra/high) [approved R4/A4](https://linear.app/codebasegraph/issue/COD-156#comment-1dbcfa5f-fb29-4cef-90b3-cfcb5fd9a113)
only for [docs/specs/CBG-TREE-01/generations.md at 0f84d2e8d91f6b302655654d9d1d8b369997121e](https://github.com/rabii-chaarani/codebaseGraph/blob/0f84d2e8d91f6b302655654d9d1d8b369997121e/docs/specs/CBG-TREE-01/generations.md)
against staging ef88173681ad139dba1239e2a2588f009c5cb58a.
All brief constraints apply, including independent checks and reviews.
D03 exceptions expire. No dev change, live store, migration, cleanup or release.

Under the same delegation and baseline, engineering_decisions_d04
[approved revision 1.1](https://linear.app/codebasegraph/issue/COD-156#comment-33c62830-c2c2-45cc-9e6c-e7bc183f2d89)
of [generations.md at c271b926f157295b59bcf7ce15a73f34f23e8fdd](https://github.com/rabii-chaarani/codebaseGraph/blob/c271b926f157295b59bcf7ce15a73f34f23e8fdd/docs/specs/CBG-TREE-01/generations.md).
Only aggregate complexity and maintainability for files.rs, inventory.rs and
mod.rs under src/storage/syntax and aggregate logical length in tests.rs
qualify. Require independent review and reasoning per finding.

Under the same authority and baseline, engineering_decisions_d04
[approved revision 1.2](https://linear.app/codebasegraph/issue/COD-156#comment-931e6667-9337-46da-a131-64981d39eb9e)
of [generations.md at 219441b1e856e85ebb210f9a4c8738f097bdfa6d](https://github.com/rabii-chaarani/codebaseGraph/blob/219441b1e856e85ebb210f9a4c8738f097bdfa6d/docs/specs/CBG-TREE-01/generations.md).
The extension covers test aggregate complexity and storage registration
only. Preserve the codec metrics and verify failed repair isolation.
