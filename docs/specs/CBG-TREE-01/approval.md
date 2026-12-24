# COD-153 · D01 approval

The maintainer selected a syntax-only major release, named nodes,
compact persisted trees, native Tree-sitter query language, only the
required text values, automatic replacement of old graphs, and only
languages with real grammars. The later decision “I don’t care about
compatibility” supersedes the earlier raw-query compatibility request.
The instruction “Implement the proposed plan” authorized implementation.
The maintainer delegated technical approvals to the engineering decisions
agent. These decisions are from the CodebaseGraph 6.0 planning and
implementation conversation. No merge or release was requested.

The delegated engineering decisions agent read and approved the following
four files at [70048a8310b085229bc80a3e6bb054584d42d6f4](https://github.com/rabii-chaarani/codebaseGraph/tree/70048a8310b085229bc80a3e6bb054584d42d6f4/docs/specs/CBG-TREE-01)
as the D01 contract and baseline evidence for
[COD-153](https://linear.app/codebasegraph/issue/COD-153)
under [COD-152](https://linear.app/codebasegraph/issue/COD-152).

- docs/specs/CBG-TREE-01/spec.md
- docs/specs/CBG-TREE-01/execution.md
- docs/specs/CBG-TREE-01/baseline.md
- docs/specs/CBG-TREE-01/tests.md

This is a delegated technical decision on a specific commit, not a claim
that the maintainer reviewed those bytes personally. The approved base is
dev 466d6faa6153fac24e1f742a39a88af7b662481d. The D01 benchmark and
reruns do not qualify the 6.0 implementation or the native platforms.

Isolated D02 preparation may proceed on the same source baseline while
D01 is in review. Require a separate brief and differential tests.
Limit D02 to the parser and grammar owners. Keep old extraction intact
until cutover. No existing test edits, live-store mutation, release or
concurrent PR handoff are authorized by this record.

[COD-153 decision entry](https://linear.app/codebasegraph/issue/COD-153#comment-958e1523-3635-4fc9-84e2-5df456e3a699)
records the maintainer's delegation, engineering_decisions sign-off,
approved hash, scope and exclusions. Subsequent measurement and
reproduction notes add evidence only.
