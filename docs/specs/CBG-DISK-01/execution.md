# COD-148 execution brief

[COD-148](https://linear.app/codebasegraph/issue/COD-148) implements
[CBG-DISK-01 revision 0.1](https://github.com/rabii-chaarani/codebaseGraph/blob/2cc9cb5c6d6d6c66c1e96b9a69cd06b8c3179707/docs/specs/CBG-DISK-01/spec.md)
against 5.2.0 main at `39ecad3eea8b028c2578aea58c63df0eb49b6b33`.
The [backlog decision](https://github.com/rabii-chaarani/codebaseGraph/blob/c4cd86a53b0421393e946ce20ff3760e626722b5/docs/specs/CBG-DISK-01/approval.md)
covers the requirements. The maintainer requested implementation of COD-148 through
COD-151 in separate PRs, then delegated technical approvals to the engineering
decisions agent and directed work to proceed without waiting for Scryer or wiki.
The maintainer retains closure, merge and release authority.

## Engineering decisions

The engineering decisions agent approved these choices in the COD-148 work session.
The coordinator owns this change. Verification and review are independent.
Keep the existing storage lifecycle and schema rebuild rules. No changes to
COD-128, explicit build policy, coverage, eviction, public options or graph formats.

- **D01-A1, R1/R3, resp-234.** Keep the payload name and bind version 3 to
  `zstd-native 0.1.2+zstd.1.5.7`, level 3, single-threaded compression per independent
  frame, a pledged length, checksum and a maximum 2 MiB window. Use a new
  identity for incompatible encoder changes. Compare repeated writes, parallel
  builds, independent decoding, typed data and physical receipts.
- **D01-A2, R2/R4, resp-235/270/238.** Read v2 and v3. Rebind compatible v2
  partitions only when building a candidate, recompute digests, and publish
  through existing guards. Compare no-op, edit, mixed, schema upgrade, managed,
  Direct and clean results. Downgrade by rebuilding into a separate clean 5.2.0
  destination while retaining the original store.
- **D01-A3, R3/R4, resp-108/109/232.** Exercise corrupt, truncated, suffixed and
  oversized frames, I/O failures, conflicts, source changes, interruption,
  cancellation and retries. Preserve the last good publication.
- **D01-A4, R2/R4, resp-233/234.** Keep physical digests and identity checks.
  Replay logical spans using a budgeted 64 KiB window without extra descriptors.
  Check live leases and runs, release, then repeat maintenance. Preserve ambiguous
  entries. No new collection authority.
- **D01-A5, R5, resp-234.** Compare matched frozen 6,435-file builds. Require
  at least 85% logical savings. Record physical allocation, protected v2 bytes,
  total store, elapsed time, peak disk and memory, cold, migration and warm runs.
  The 6,420-file Cloud checkout supplies preliminary evidence only.

## Write scope

- Cargo.toml and Cargo.lock, src/artifact_store.rs, artifact_store keys and
  envelope modules, new codec and frame tests, execution parallel planner and
  cache migration, legacy association projection, validation and witness reads.
- The delegated fixture decision covers decoding and reframing for
  `artifact_store_rejects_prior_format_envelopes`,
  `corrupt_existing_artifact_is_preserved_on_prepublication_failure` and
  `dc_legacy_cache_projection_rejects_a_duplicate_entry`. Keep every assertion
  and the original invalid semantics inside otherwise valid v3 frames.
- Record exact changed paths with final evidence. Run workspace checks, lint,
  repository duplication and dead-code checks, independent correctness and
  performance verification, then fresh adversarial review before PR handoff.
