# COD-162 · D10 qualification brief, revision 1

[Issue](https://linear.app/codebasegraph/issue/COD-162) · [R10/A10](spec.md) · [Protocol](baseline.md) · [Checks](tests.md)

The coordinator owns evidence and verification on staging ce0ba47402533b543ffdbfe567872e4ff40135b6 after D09 #822. The approved D01 contract d707799f22b5449bae458a3ceb5962b90cfd7b6c and maintainer instructions govern. Engineering Decisions approves exact scope only. The maintainer requires sole execution, so disclose unavailable independent human or agent review separately. Repository memory and architecture are advisory where older than the syntax contract. No Scryer integration is available.

## Evidence only

Writable files under docs/specs/CBG-TREE-01 are qualification.md, qualification-approval.md, qualify.py, test_qualify.py, navigation.py, test_navigation.py, qualification-results.md and qualification-data.json.gz. Use Python standard library on Linux and unmodified CLI and stdio MCP entry points. Preserve all existing tests, application behavior, workflow checks, supported targets and published version. Any product fixes or CI changes need a separate decision. No deployment, release, dev change or live store.

1. Rebuild 570d0cd234b8e3d8b3c20e4775965a7ae261b49e and v4.2.1 53c8555f78102846fa4e3f4486543d52e04574c4 from locked sources. Freeze the D01 eight-file fixture and a separate whole fixture with the same code plus Markdown. Use isolated temporary repositories and matching debug settings. Measure three alternating matched pairs per scenario in baseline.md, including real predecessor stores. Keep old and new logs, hashes, failures, hardlink-aware allocation, open deleted files, process costs and sampling limitations. Report each cohort separately. Missing measurements never pass.
2. Check offline structural results against direct parser evidence and exercise persistent stdio navigation with one warm-up and 100 requests. Report native query cold and warm samples separately. Reconcile stale-source and failure tests. Require all R10 numerical targets unchanged.
3. Test harness accounting, failures, ordering and latency calculations red then green. Run workspace baseline, affected suites and package, policy and quality checks. Record actual commands and immutable inputs. Assess D09 metrics and performance exceptions explicitly. Keep incomplete targets open.
4. Deliver the verified evidence PR to staging, then use a main PR for hosted Linux, Windows x64 and macOS ARM64 checks. Require green CI and resolved qualification gates before merging main. Compare remote trees after each authorized merge. Retain failed trials and report any missing native evidence. No exception is inherited for main.
