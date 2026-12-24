# D01 baseline and qualification protocol

Unchanged dev 466d6faa6153fac24e1f742a39a88af7b662481d, Linux x86-64,
Rust 1.98.1, overlay filesystem, test profile without debug information.
The local binary SHA-256 was
`4ada26611bad80dfa7a729c1335cff4be24eb16407a9b392a6d879459dc49e0f`.
This is a reproducibility control, not a release-scale result. Compilation
and the workspace suite shared the host. No live graph was opened for writing.

| Direct trial | Wall seconds | Start bytes | Observed peak | Final bytes | Parsed / reused | Nodes / edges |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Cold | 31.364 | 0 | 40,312,832 | 36,847,616 | 8 / 0 | 2,234 / 4,393 |
| One edit | 28.305 | 36,847,616 | 73,555,968 | 37,261,312 | 1 / 7 | 2,242 / 4,410 |

File blocks are counted once per device and inode. Peak is a sampled
lower bound. Totals omit directory metadata, external runtime caches
and report files. The existing ontology defines these row counts.
A2 compares named-node coverage with Tree-sitter directly.

## Reproduction

Check out the source baseline in a clean worktree. Supply the platform
extensions and run the following command with a new target directory.

```sh
CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR=/workspace/scratch/tree6-target cargo test --locked --workspace --no-fail-fast -j 3
```

Save the Python 3.12 block below outside the checkout. Pass the resulting
debug/codebase-graph binary and an absent fixture path under an existing
empty scratch directory. Use the same absolute root for paired trials on
fresh volumes. The original root was /workspace/scratch/tree6-fixture.

```python
import hashlib, json, os, subprocess, sys, time
from pathlib import Path

cli = Path(sys.argv[1]).resolve(strict=True)
root = Path(sys.argv[2]).absolute()
root.mkdir()
source = root / "src"
source.mkdir()
for i in range(8):
    (source / f"unit{i}.rs").write_text(
        "".join(f"pub fn item_{i}_{j}(x: i64) -> i64 {{ x + {j} }}\n" for j in range(16))
    )

def allocated():
    seen = {}
    for p in (root / ".codebaseGraph").rglob("*"):
        try:
            st = p.lstat()
            if p.is_file():
                seen[st.st_dev, st.st_ino] = st.st_blocks * 512
        except FileNotFoundError:
            continue
    return sum(seen.values())

def measure(mode):
    start = time.monotonic()
    peak = initial = allocated()
    cmd = [cli, "build", "--repo-root", root, "--mode", mode, "--no-git", "--single-thread", "--json"]
    with (root.parent / (root.name + "-" + mode + ".json")).open("xb") as out:
        proc = subprocess.Popen(cmd, cwd=root, stdout=out)
        while proc.poll() is None:
            peak = max(peak, allocated())
            time.sleep(0.05)
    final = allocated()
    print(mode, proc.returncode, round(time.monotonic() - start, 3), initial, max(peak, final), final, flush=True)
    if proc.returncode:
        sys.exit(proc.returncode)

print(hashlib.file_digest(cli.open("rb"), "sha256").hexdigest(), flush=True)
measure("full")
with (source / "unit0.rs").open("a") as f:
    f.write("pub fn extra() {}\n")
measure("changed")
```

## Qualification protocol for A10

Freeze a manifest of source paths, SHA-256 hashes, filters, grammar
versions and settings. Pin control and candidate commits and record OS,
CPU, memory, filesystem, compiler, profile and available space.
Use the [platform contract](../CBG-PLAT-01/spec.md) on current stable
macOS ARM64 and Windows x64. Keep Linux evidence separate. Use three
or more isolated matched pairs in alternating order, each starting
from equal state. Compare cold, no-op, one edit, rename, deletion,
full replacement and automatic migration independently.

Measure logical and allocated bytes for trees, indexes, manifests,
scratch, retained legacy bytes and complete stores. Capture every
allocation lifetime including unlinked open files, compare simultaneous
per-volume totals and subtract initial allocation for additional peak.
Record wall time, CPU, peak RSS and written bytes. Use the largest
candidate versus smallest control for storage, cold time and additional
peak. Report absolute peaks too. With one warm-up then 100 identical
ordered navigation requests in a persistent process, report the 95th
sorted time and the full sample set. Record native query cache hits,
cold misses, eviction and mixed workloads separately. Report failed
runs, sample gaps and changes in eligibility. Missing evidence leaves
the corresponding target open.

## Initial workspace observations

The first library run had 445 passes and 49 failures. The forced Cargo
test home lacked JSON and FTS extensions. The download endpoint returned
HTTP 403. After installing the repository environment's cached 0.19.0
Linux extensions in the isolated test home, all 49 failed cases passed
on the same library binary with one thread and exact test filters.

| Extension | SHA-256 |
| --- | --- |
| JSON | 39c51fa9b1915590a500eef732c76913aeb10cd942e46e1c259497e609b97426 |
| FTS | 3ae7d7787aca397102e4a30a26ec2824884c3a66a2228c9e6997a9cfbc97a144 |

The 49 exact filters are recorded below.

- `adapters::cli::tests::dispatch_materialize::git_diff_plan_scopes_to_changed_paths`
- `adapters::cli::tests::dispatch_materialize::materialize_css_source_root_without_profiles`
- `adapters::cli::tests::dispatch_materialize::materialize_empty_project_from_native_request`
- `adapters::cli::tests::dispatch_materialize::materialize_html_source_root_without_profiles`
- `adapters::cli::tests::dispatch_materialize::materialize_javascript_source_root_without_profiles`
- `adapters::cli::tests::dispatch_materialize::materialize_python_source_root_without_python_request`
- `adapters::cli::tests::dispatch_materialize::materialize_typescript_and_tsx_source_root_without_profiles`
- `adapters::cli::tests::dispatch_materialize::materialize_webassembly_source_root_without_profiles`
- `adapters::cli::tests::dispatch_materialize::parallel_materialize_reports_progress_events`
- `adapters::cli::tests::dispatch_materialize::plan_lists_rebuild_delete_skip_and_ignore_paths`
- `adapters::cli::tests::dispatch_materialize::setup_materializes_graph_and_writes_config`
- `adapters::cli::tests::graph::graph_context_explicit_node_reads_neighbors`
- `adapters::cli::tests::graph::graph_context_query_mode_uses_search_payload`
- `adapters::cli::tests::graph::graph_health_keeps_legacy_storage_readable_but_requires_reinstall_for_writes`
- `adapters::cli::tests::graph::graph_health_reports_native_database`
- `adapters::cli::tests::graph::graph_layers_search_syntax_and_preserve_hybrid_context_structure`
- `adapters::cli::tests::graph::graph_query_binds_json_parameters`
- `adapters::cli::tests::graph::graph_query_reads_native_database`
- `adapters::cli::tests::graph::graph_query_reports_truncation_without_materializing_all_rows`
- `adapters::cli::tests::graph::graph_search_default_output_is_block`
- `adapters::cli::tests::graph::graph_search_reads_native_fts_indexes`
- `adapters::cli::tests::graph::setup_indexes_documented_language_defaults`
- `adapters::cli::tests::install::install_agent_hooks_provisions_daemon_when_mcp_registration_is_skipped_or_stdio`
- `adapters::cli::tests::install::install_configures_selected_agent_hook_and_persists_advisory_ownership`
- `adapters::cli::tests::install::install_skips_materialization_when_graph_state_already_exists`
- `adapters::cli::tests::install::install_writes_schema_v3_managed_config_without_static_database_or_manifest_paths`
- `adapters::cli::tests::install::mcp_install_agent_hooks_provisions_http_daemon_for_stdio_registration`
- `adapters::cli::tests::install::mcp_install_preserves_explicit_stdio_compatibility`
- `adapters::cli::tests::install::mcp_install_reports_copilot_studio_metadata`
- `adapters::cli::tests::install::mcp_install_writes_generic_client_config`
- `adapters::cli::tests::install::reinstall_dry_run_leaves_existing_graph_state`
- `adapters::cli::tests::install::reinstall_hook_selection_removes_only_deselected_managed_clients`
- `adapters::cli::tests::install::reinstall_recreates_graph_state_and_materializes_again`
- `adapters::cli::tests::install::reinstall_rejects_custom_mcp_entry_without_changing_it`
- `adapters::cli::tests::install::reinstall_with_agent_hooks_none_preserves_hook_files_and_ownership`
- `adapters::cli::tests::install::uninstall_dry_run_reports_without_removing_files`
- `adapters::cli::tests::install::uninstall_removes_recorded_hooks_independent_of_mcp_client`
- `adapters::cli::tests::install::uninstall_removes_repo_state_instruction_blocks_and_matching_mcp_entry`
- `adapters::cli::tests::mcp::mcp_graph_query_binds_json_parameters`
- `adapters::cli::tests::mcp::mcp_http_enforces_bearer_token_when_configured`
- `adapters::cli::tests::mcp::mcp_http_handles_initialize_list_call_and_protocol_errors`
- `adapters::cli::tests::mcp::mcp_stdio_refresh_policy_off_is_watcher_free`
- `adapters::cli::tests::mcp::mcp_stdio_serves_tools_and_tool_errors`
- `adapters::cli::tests::watch::changed_build_recovers_when_manifest_loses_existing_file_entry`
- `adapters::cli::tests::watch::unchanged_refresh_keeps_generation_but_explicit_build_still_publishes`
- `adapters::cli::tests::watch::watch_auto_backend_refreshes_after_probe_resolution`
- `adapters::cli::tests::watch::watch_once_runs_single_refresh_and_exits`
- `adapters::cli::tests::watch::watch_poll_backend_refreshes_after_create`
- `api::graph_read::tests::manifest_without_backend_metadata_uses_legacy_ladybug_fts`
