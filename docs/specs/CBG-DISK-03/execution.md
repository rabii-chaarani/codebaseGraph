# COD-150 execution and evidence

[COD-150](https://linear.app/codebasegraph/issue/COD-150) implements
[CBG-DISK-03 revision 0.1](https://github.com/rabii-chaarani/codebaseGraph/blob/bab584e46d1a06d6a59f3210a476b984503c0d09/docs/specs/CBG-DISK-03/spec.md)
on 5.2.0 main `39ecad3eea8b028c2578aea58c63df0eb49b6b33`.
The [backlog decision](https://github.com/rabii-chaarani/codebaseGraph/blob/d26cfea25a6d47ecf0583821eeaf9e21d1d1544b/docs/specs/CBG-DISK-03/approval.md)
records the repository-wide scope. The maintainer requested implementation
and delegated technical approval to the engineering decisions agent, who
approved the single root rule and this report for a draft PR to main.
The maintainer retains closure and release authority.

The coordinator owns only `.codebaseGraphignore` and this report.
D03-R1–R4 use existing source selection, ignore reading, watch filtering
and publication. No new architecture claim or dependency is required.
D03-A1 compares selected sets. A2 compares existing and clean publications
and edits. A3 checks the native build, WAT facts, package and a second root.
A4 checks interruption, reader protection, disk usage and rule removal.

## Linux x86-64 results

**D03-A1 · resp-126, resp-127, resp-e45rc5.** With 4.6 GiB free and no
checkout watcher running, extract `git archive 39ecad3` and run the 5.2.0
debug CLI `plan --repo-root ROOT --no-git --mode full --json` before and
after copying just the root rule. Compare `rebuilt_paths` as sets. The
control selected 6,420 paths and the candidate 6,419. Only
`vendor/tree-sitter-wat/src/parser.c` disappeared. The scanner and all
three headers stayed eligible. This checkout differs from the spec's Mac
snapshot. The previous production graph was left alone.

**D03-A2 · resp-72, resp-238.** In two separate roots use a small C
function at the target, a sibling scanner, another parser.c, plain C,
a header, a WAT function and a README mentioning the target. The
pre-change assertion failed with seven selected files on both sides.
The actual rule removed just the target from one root. The other root
continued to select seven until its own rule was applied.

Run `build --no-git --mode full --json` and reconcile the original graph
with `--mode changed`. All six remaining artifact keys were reused.
The clean and reconciled manifests matched by path, content hash and
per-file node and edge counts. Both graphs had 98 nodes and 144 edges,
down from 116 and 168. Semantic and syntax searches for the generated
function changed from hits to empty results. The watched graph returned
zero SyntaxCapture rows at the path. The Function query using
`n.qualified_name` kept the scanner, other parser and WAT function.
An initial probe using `n.name` failed binding and was corrected.

Editing only the target gave an empty changed plan and `watch --once`
reported zero rebuilds and no write. Database and manifest hashes and
mtimes held. A live poll watcher (300 ms poll, 100 ms debounce) stayed
idle for eight seconds after the target edit, then reported one changed
path and rebuilt one file for the adjacent ordinary C edit. An invalid
UTF-8 ignore file failed planning without changing the publication.

| Direct publication | Active v2 payloads | Database | Six search files |
| --- | ---: | ---: | ---: |
| Control | 216,836 / 229,376 | 8,445,952 / 8,450,048 | 17,226 / 32,768 |
| Changed | 183,590 / 192,512 | 8,028,160 / 8,028,160 | 14,728 / 32,768 |
| Clean second root | 183,632 / 192,512 | 8,028,160 / 8,032,256 | 14,729 / 32,768 |

Each pair gives logical bytes and allocated bytes (st_blocks × 512).
Only manifest-referenced payloads and active files are counted. Shadows
and retained generations are excluded. These miniature fixtures establish
behavior. They do not measure full-repository savings or add savings
from a compressed representation.

**D03-A3 · resp-126.** The baseline workspace build compiled the product.
The 13 tests matching `webassembly watch_filter plan_lists_rebuild` passed
before and after. The WAT sample produced 21 raw nodes and 34 raw edges
and the graph returned `$wat_keep`. Both vendored C translation units
compiled with `cc -std=c11` and the vendor source include path. The parser
remained tracked as blob `6eefc9c219437c0f198fa98ed35594a4ffef0a00`.
The archive from `cargo package -p codebase-graph --locked --offline
--allow-dirty --no-verify` contained both C sources among 5,488 files.
Cargo warned about the existing yanked pin-project-lite 0.2.17 lock entry.

**D03-A4 · resp-108, resp-109, resp-233.** Removing just the rule and
running changed mode restored seven Direct entries, including the edited
target. The neighboring edit yielded the same six content hashes and
per-file counts with the one-shot and polling watchers.

Independent verification used a managed three-source fixture with a
larger miniature parser, WAT sample and scanner. Interrupting the first
schema phase with SIGINT left the active pointer, database and active
payload hashes unchanged. The guarded reader returned the same row.
Retrying while leased removed only the target from active coverage.
Its syntax captures fell from 54 to zero and its search hit disappeared.
Both retained keys and payload hashes matched. Three maintenance attempts
preserved the leased database and target payload.

| Managed active publication | Active v2 payloads | Database | Six search files |
| --- | ---: | ---: | ---: |
| Control | 241,281 / 249,856 | 9,093,120 / 9,097,216 | 16,841 / 32,768 |
| Retry | 72,349 / 77,824 | 5,574,656 / 5,574,656 | 6,260 / 24,576 |

Whole managed state file totals were 12,061,178 / 19,529,728 before
the rule, 17,552,271 / 24,403,968 after retry and 17,542,438 / 24,350,720
after 72 post-release maintenance attempts. Maintenance remained partial.
The former database and payload were still present. Eventual reclamation,
the full Mac rebuild and cross-platform qualification remain open.
The Direct reversal returned 13 syntax captures for the edited target.

For rollback, remove this one line, check available space, and allow
normal reconciliation to publish. Keep protected files in place and
use ordinary lease-aware maintenance. No scanner code, build settings,
installer defaults, existing tests or local runtime configuration changed.

Managed reversal restored the three paths, 54 captures, search ID,
payload hashes and all six search files. Database size matched the
control but its bytes differed. The single Linux debug runs took
249.331 seconds for install, 24.030 to SIGINT, 189.338 for the retry
and 213.917 to restore. Peak RSS was 166,244, 44,312, 158,492 and
170,640 KiB respectively. These runs establish no speed threshold.
