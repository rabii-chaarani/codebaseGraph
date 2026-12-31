# A1 · COD-223 · Linux development baseline

At staging 1623dc5dc310930dca4278580f18b72210de73ba the v6 debug binary built 5,609 artifacts in the isolated worktree with build --repo-root . --no-git --json. Generation d9a1cea64d70a8cb43a601f8f1c8291e3f8be46c4f5bd9eafb095d34410b00c0 identified failure at byte 1194, ordinal 253 of src/api/syntax/read.rs. The graph search led to the graph_read modules. The installed cloud graph command advertises the older ontology contract, so this run used the repository build.

Five separate invocations each, with --repo-root . --json. Elapsed milliseconds including process startup, snapshot open and JSON parsing, measured using Python time.monotonic while the workspace suite was running. These are discovery costs, not warm resolver targets.

| Command | Samples | Median |
|---|---|---|
| codebase-context --path src/api/syntax/read.rs --byte 1194 | 889, 482, 678, 516, 662 | 662 |
| codebase-search --path src/api/syntax/read.rs --label failure | 567, 647, 575, 636, 554 | 575 |
| codebase-search --label failure | 9650, 10251, 9704, 10814, 9960 | 9960 |

Path selection avoids unrelated tree decoding. A result limit alone cannot bound search work. Resolve forward from one file and count candidate discovery against reverse traversal budgets. Reuse the request snapshot and decode each selected path once within the request.

AST Metrics 0.44.0 on Linux amd64, unmodified root configuration and empty ignore baseline. Plain ast-metrics lint exited 1 with 472 findings across 126 files plus a project-level dependency finding included in the total. Rules reported 127 method lengths, 104 complexity, 95 method logical lengths, 62 maintainability, 43 file logical lengths, 23 file lengths, 17 coupling and 1 community violation. This includes 38 vendored compression files. Keep repository findings visible, without accepting new violations or changing thresholds.
