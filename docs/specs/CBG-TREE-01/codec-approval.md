# COD-155 · D03 main approval

Under the maintainer's delegation to Engineering Decisions for sequential
reviewed PRs to main, engineering_decisions_d03_main (gpt-6.3-astra/high)
[approved R3/A3](https://linear.app/codebasegraph/issue/COD-155#comment-3b892479-da5f-461f-9fd6-adf0c5d92db4)
in [docs/specs/CBG-TREE-01/codec.md at f470427628b4ef0f0d0a68c12c13f1e421157401](https://github.com/rabii-chaarani/codebaseGraph/blob/f470427628b4ef0f0d0a68c12c13f1e421157401/docs/specs/CBG-TREE-01/codec.md)
against main cbf92991364f710e8d06c2a94a0ec857ebf15e9e.
Share D02 validation, preserve legacy lookup, reject conflicting known profiles
and distinguish alias keys by resolved grammar. Only vendor tree
77a49aee81a20ab51b24669fbdd932d7d598b191 and the brief's explicit quality
dispositions are covered. All verification and review gates remain binding.
This decision covers implementation and PR only. No storage integration,
dev change, deployment or release.

Engineering Decisions approved [amendment 2.1 at a49eb3b17aa7f4364e7f68ee5cce0eb1cdcb6ea1](https://github.com/rabii-chaarani/codebaseGraph/blob/a49eb3b17aa7f4364e7f68ee5cce0eb1cdcb6ea1/docs/specs/CBG-TREE-01/codec.md)
under the same delegated authority after confirming the unused declaration
failure for both library and test targets. Remove only the module-local alloc
declaration and record that change in UPSTREAM.md. Retain the crate root
declaration and all quality gates. No new lint allowance.

Engineering Decisions approved [revision 2.2 at 2176d3971d7a4db10537fecc08c263c4cc2f0525](https://github.com/rabii-chaarani/codebaseGraph/blob/2176d3971d7a4db10537fecc08c263c4cc2f0525/docs/specs/CBG-TREE-01/codec.md)
under the same delegation. Only the specified compression identifiers in
the five encoder files and attribution may change. Keep upstream comments,
test names, values and operations. Verify inverse substitution matches
0a641da, preserving the existing fast.rs seed parameters. No suppression,
alert dismissal or workflow change. Require frame parity and hosted CodeQL.
