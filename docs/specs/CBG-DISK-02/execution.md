# COD-149 · Rejected DDL timing experiment

Historical evidence only. See [the ART trial](art-execution.md) for the current implementation.

[Linear issue](https://linear.app/codebasegraph/issue/COD-149) ·
[CBG-DISK-02 revision 0.1](https://github.com/rabii-chaarani/codebaseGraph/blob/33a6c308a55501c51b46abe4ad1e56184419233d/docs/specs/CBG-DISK-02/spec.md) ·
[Backlog approval](https://github.com/rabii-chaarani/codebaseGraph/blob/c4cd86a53b0421393e946ce20ff3760e626722b5/docs/specs/CBG-DISK-02/approval.md) ·
[Rejected implementation and tests](https://github.com/rabii-chaarani/codebaseGraph/compare/39ecad3eea8b028c2578aea58c63df0eb49b6b33...4122d4879874a15b06aa8458492455ff34bc56b1)

**Decision.** Keep 5.2.0 at `39ecad3`. Moving relationship definitions to
a separate schema phase saved 212,992 bytes on a five-file graph and cost
512,000 bytes on a two-file graph with search. The maintainer delegated
technical decisions to the engineering decisions agent, which approved
the bounded experiment and rejected promotion after the regression.
This follows the spec's failure rule. No production code from this experiment remains.

## D02-A1 · R1 · resp-101

[Per-phase measurements](phases.csv) record the size at the next guarded
request, including the prior checkpoint and close. The last sample follows
publication. Deltas include page reuse and engine metadata. WAL peaks and
exact per-table overhead cannot be isolated from these observations.

| Direct boundary | Control logical | Control allocated | Candidate logical | Candidate allocated |
| --- | ---: | ---: | ---: | ---: |
| Initial schema | 356,352 | 356,352 | 143,360 | 143,360 |
| 23 node COPYs including reified edges | 7,344,128 | 7,348,224 | 3,198,976 | 3,198,976–3,203,072 |
| 23 primary-key indexes | 24,338,432 | 24,342,528 | 23,920,640 | 23,924,736 |
| Before first connector COPY | 24,338,432 | 24,342,528 | 24,248,320 | 24,252,416 |
| 45 connector COPYs and close | 27,152,384 | 27,156,480 | 26,939,392 | 26,943,488 |

In the control, index creation accounted for 16,994,304 bytes of net file
growth. Most early savings disappeared during index creation. The candidate
moved only generated relationship definitions, preserving statement order,
all fields, both endpoints, early indexes on repeated tables and post-load
search. Each isolated phase retained its checkpoint. The fallback used its
existing connection. Public caller-supplied SQL was unchanged.

Guarded statement replay on the same inputs reproduced the two final sizes.
Moving the definitions before the deferred indexes saved zero. Splitting
them into two later groups saved another 16 KiB at the price of another
worker and checkpoint. Neither justified a second implementation.

| Synthetic syntax fixture | Control allocation | Candidate allocation |
| --- | ---: | ---: |
| 128 captures, fan-out 2 | 3,878,912 | 3,817,472 |
| 4,096 captures, fan-out 2 | 8,597,504 | 8,540,160 |
| 4,096 captures, fan-out 64 | 8,523,776 | 8,462,336 |
| 4,096 captures, fan-out 2, unique text | 10,072,064 | 10,014,720 |

Each synthetic tree had one fewer ordered edge than captures. Summary and
text were identical 192-byte strings repeated across rows except in the
unique case. All fields and edges remain queryable. A read-only 4 KiB
block survey found at most 2,441,216 all-zero bytes in the Cloud checkout's
2,927,357,952-byte graph (0.0834%). That upper bound rules out meaningful
savings here from sparse allocation alone.

## D02-A2 and A3 · R2–R4 · resp-100/72/101/274

Three Direct pairs used the same five Rust and Python files on the same
Linux filesystem with v2 parsing cache, Rust 1.98.1 debug builds, Ladybug
0.19.0 and search disabled. The largest candidate was smaller than the
smallest control by 0.7843% for the DB and 0.7842% for the DB plus manifest.
Each bundle had one 2,196-byte manifest occupying 4,096 bytes. No sidecars.
Allocated bundle sizes were 27,160,576 and 26,947,584 bytes respectively.
The third control attempt (b3) failed to launch a guarded worker before
publication. It contributed no size and b4 used a fresh candidate.

| Run | Wall s | wait4 RSS KiB | DB high-water bytes | Sampled peak and final state allocation | Reopen ms | Ordered query ms | CLI query s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| b1 | 324.081 | 212632 | 187588608 | 43159552 | 1757.581 | 33.075 | 1.276 |
| b2 | 618.054 | 214424 | 188906496 | 43159552 | 1882.441 | 8.075 | 0.839 |
| b4 | 364.877 | 214164 | 189125632 | 43159552 | 422.448 | 6.031 | 0.449 |
| a1 | 373.916 | 212900 | 186669056 | 43061248 | 645.328 | 8.469 | 0.866 |
| a2 | 509.008 | 212436 | 182649856 | 43061248 | 445.595 | 14.794 | 2.340 |
| a3 | 364.972 | 221900 | 186909696 | 43061248 | 188.501 | 16.705 | 0.353 |

The one-second state samples include runs and cache. They can miss short
peaks. The wait4 statistic is not a simultaneous process-tree measurement.
Shared host load limits timing conclusions.

Independent checks on byte-identical copies matched manifests, 304 native
cases and 23 CLI cases. They covered all 62 node tables, 50 connector
tables, 3,903 physical node rows, 5,108 connectors, 967 ordered syntax
paths, 23 primary-key hits, misses, invalid queries and explicit contexts.
Ranked queries on the Direct runs returned the same missing-FTS error.

### Reproduce the Direct fixture

Build each revision with the locked workspace dependencies. Use the same
absolute test root for each run and archive each closed state separately.
Create a fresh `src` directory in that root and run this Python 3 fragment
from the root. All source files use UTF-8 and LF endings.

```python
from pathlib import Path
src = Path("src")
for group, count in enumerate([2, 2, 42]):
    lines = (
        f"/// Repetition and non-ASCII accents café numéro {i}\n"
        f"pub fn alpha_{group}_{i}(value: u64) -> u64 {{ let local = value + {i}; local + {group} }}\n"
        for i in range(count)
    )
    (src / f"group_{group}.rs").write_text("".join(lines), encoding="utf-8")
(src / "lib.rs").write_text(
    "pub fn café(value: u64) -> u64 { value + 7 }\n"
    "pub fn alpha_seed(value: u64) -> u64 { café(value) }\n", encoding="utf-8")
(src / "service.py").write_text(
    'def greet(name):\n    return f"café {name}"\n\n'
    'def alpha_user(value):\n    return greet(value)\n', encoding="utf-8")
```

Run `codebase-graph build --repo-root "$PWD" --mode full --no-git --no-fts --parallel --max-parallelism 2 --json`.
Observe each new worker request in the test root's Direct phase directory.
Record the candidate's `st_size` and `st_blocks * 512` before each phase
and measure the published database and manifest again after exit. Check
that all 92 control or 93 candidate requests were observed. Verify reopened
output with `graph-query 'MATCH (n:Function) RETURN n.id, n.qualified_name ORDER BY n.id'`.
Exclude no successful samples. Reject the experiment if either maximum
candidate allocation meets or exceeds the corresponding minimum control.

### Managed comparison with search

Use a separate fresh managed root with a schema-version-2 config pointing
at that root. Set `src/lib.rs` to the first two lines and `src/user.rs` to
the third line below. Use a final newline on both files.

```rust
pub fn delta(value: usize) -> usize {value+1}
pub fn wrapper() -> usize {delta(3)}
pub fn delta_user() -> usize {crate::delta(4)}
```

Run `build --mode full --no-git --single-thread --json`, change `value+1` to
`value+2`, and repeat with `--mode changed`. Use `--repo-root` for each call.
Check semantic, syntax and hybrid search with `delta` and `zzzabsent` plus
context for `delta` using `--no-refresh --detail slim --json`. Include the
manifest and all six search files in each bundle.

A guarded replay of the edited managed staging files without the search
writer also reproduced growth. After the final index the control used
6,307,840 logical bytes and the candidate 4,698,112. The candidate passed
the control during TO_Contains loading and finished at 7,954,432 versus
7,442,432. This locates the change in file growth during endpoint loading.
It does not establish an engine-internal cause.

| Build | DB allocation | Required bundle | Whole generation | Wall s | wait4 RSS KiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| Control cold | 7,458,816 | 7,491,584 | 7,503,872 | 431.578 | 168748 |
| Candidate cold | 7,970,816 | 8,003,584 | 8,015,872 | 256.430 | 167320 |
| Control edit | 7,442,432 | 7,475,200 | 7,487,488 | 289.732 | 166968 |
| Candidate edit | 7,958,528 | 7,991,296 | 8,003,584 | 231.356 | 170204 |

All 20 ordered JSON comparisons matched, including three equal-score syntax
hits and empty searches. All six search file hashes matched at each stage.
The managed cold bundle grew 512,000 bytes and the edit bundle grew 516,096.
This is one observed managed pair. Neither the sample nor the Cloud graph
substitutes for the specified Mac reference.

## D02-A4 · R4 · resp-108/109/232

The candidate passed 97 writer and staging tests, including a failing
relationship creation that stopped before endpoint COPY. Four of five
`copy_phase_process` cases passed against that binary. A guardian command
rejection interrupted the managed and Direct acknowledgement fault test.
The full interruption, low-space, stale-base, lease and native platform
matrix was not qualified. This experiment left fallback, recovery and publication unchanged.

The engineering decisions agent's rejection keeps this issue open for
another strategy. The independent verifier used gpt-6.2-sol at high effort.
The adversarial reviewer used gpt-6.2-sol at max effort. Scryer and wiki
reconciliation were unavailable and the maintainer waived waiting for them.
