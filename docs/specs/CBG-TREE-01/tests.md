# 6.0 test inventory

Source at 466d6fa. This inventory groups literal Rust test attributes by
owner, including platform-conditional tests. It does not count generated
cases or represent executed results. Reproduce with
`git grep -nE '^[[:space:]]*#\[([^]]*::)?test\]' 466d6fa -- '*.rs'`.
All existing assertions remain in place. Review each affected test at
the pinned implementation baseline before requesting any change.
Proposals by behavior follow. Shared suites can span multiple gates.

| Group | Existing behavior and proposed replacement coverage |
| --- | --- |
| Parse | Preserve source discovery and grammar selection. Check raw named nodes, spans and errors against the native cursor. Replace semantic promotion and document indexing expectations with syntax fidelity and explicit unsupported-format behavior. |
| Storage | Keep ownership, concurrent reads, recovery and corruption tests. Replace graph DB and COPY specifics with frame and index validation, durable publish and retirement cases. |
| Query | Preserve admission, cancellation, truncation and deterministic ordering. Replace semantic ranks, Cypher rows and inferred relations with offline structural matches, native patterns and explicit stale results. |
| Interface | Keep process isolation, discovery, configuration, watcher and transport error guarantees. Replace HTTP, semantic tools and query payloads with stdio syntax contracts and rejection of old options. |
| Integration | Retain platform, packaging and wiki protections. Adapt graph-specific integration to syntax context and validate behavior without an ontology dependency. |

## Baseline files

| Owner | File | Test attributes |
| --- | --- | ---: |
| Integration | `crates/k-wiki/src/adapters/install.rs` | 3 |
| Integration | `crates/k-wiki/src/api/facade.rs` | 1 |
| Integration | `crates/k-wiki/src/api/registry.rs` | 1 |
| Integration | `crates/k-wiki/src/graph_context.rs` | 3 |
| Integration | `crates/k-wiki/src/model.rs` | 2 |
| Integration | `crates/k-wiki/tests/api_integration.rs` | 27 |
| Integration | `crates/k-wiki/tests/authoring.rs` | 14 |
| Integration | `crates/k-wiki/tests/bundle_reader.rs` | 10 |
| Integration | `crates/k-wiki/tests/compilation.rs` | 5 |
| Integration | `crates/k-wiki/tests/conformance.rs` | 4 |
| Integration | `crates/k-wiki/tests/diagnostic_transports.rs` | 8 |
| Integration | `crates/k-wiki/tests/diagnostics.rs` | 12 |
| Integration | `crates/k-wiki/tests/memory.rs` | 8 |
| Integration | `crates/k-wiki/tests/projection.rs` | 4 |
| Integration | `crates/k-wiki/tests/refresh.rs` | 8 |
| Integration | `crates/k-wiki/tests/rendering.rs` | 6 |
| Integration | `crates/k-wiki/tests/search.rs` | 5 |
| Integration | `crates/k-wiki/tests/transports.rs` | 11 |
| Integration | `crates/xtask/src/ci.rs` | 35 |
| Integration | `crates/xtask/src/macos.rs` | 5 |
| Integration | `crates/xtask/src/macos_installer_tests.rs` | 5 |
| Integration | `crates/xtask/src/main.rs` | 58 |
| Integration | `crates/xtask/src/native_tests.rs` | 3 |
| Integration | `crates/xtask/src/native_tests/shards.rs` | 3 |
| Integration | `crates/xtask/src/release.rs` | 18 |
| Integration | `crates/xtask/src/release/workflow_tests.rs` | 36 |
| Interface | `src/adapters/cli/agent_hooks.rs` | 1 |
| Interface | `src/adapters/cli/tests/dispatch_materialize.rs` | 28 |
| Interface | `src/adapters/cli/tests/install.rs` | 17 |
| Interface | `src/adapters/cli/tests/mcp.rs` | 9 |
| Interface | `src/adapters/cli/tests/watch.rs` | 30 |
| Interface | `src/adapters/cli/watch/command.rs` | 1 |
| Interface | `src/adapters/mcp/daemon.rs` | 8 |
| Interface | `src/adapters/mcp/dispatcher.rs` | 7 |
| Interface | `src/adapters/mcp/http.rs` | 5 |
| Interface | `src/adapters/mcp/state.rs` | 4 |
| Interface | `src/adapters/mcp/tools.rs` | 2 |
| Interface | `src/agent_hooks.rs` | 12 |
| Interface | `src/api/boundary_tests.rs` | 7 |
| Interface | `src/api/contracts.rs` | 2 |
| Interface | `src/api/core.rs` | 12 |
| Interface | `src/api/facade.rs` | 1 |
| Interface | `src/api/lifecycle.rs` | 28 |
| Interface | `src/api/normalization.rs` | 6 |
| Interface | `src/api/presenter.rs` | 2 |
| Interface | `src/api/refresh.rs` | 23 |
| Interface | `src/bootstrap.rs` | 1 |
| Interface | `src/client_config.rs` | 10 |
| Interface | `src/client_process.rs` | 10 |
| Interface | `src/coordinator.rs` | 24 |
| Interface | `src/coordinator/tests.rs` | 18 |
| Interface | `src/error.rs` | 1 |
| Interface | `src/hash.rs` | 2 |
| Interface | `src/mcp_client.rs` | 5 |
| Interface | `src/process_lifecycle/mod.rs` | 9 |
| Interface | `src/process_lifecycle/unix.rs` | 5 |
| Interface | `src/process_lifecycle/windows.rs` | 5 |
| Interface | `tests/agent_hooks_process.rs` | 7 |
| Interface | `tests/auto_repo_root.rs` | 4 |
| Interface | `tests/coordinator_process.rs` | 2 |
| Interface | `tests/http_admission_process.rs` | 1 |
| Interface | `tests/http_daemon_process.rs` | 3 |
| Interface | `tests/native_request_identity.rs` | 2 |
| Interface | `tests/refresh_recovery_process.rs` | 11 |
| Interface | `tests/support/lifecycle_faults.rs` | 16 |
| Interface | `tests/windows_client_discovery.rs` | 7 |
| Parse | `src/parser/mod.rs` | 14 |
| Parse | `src/partition_builder.rs` | 1 |
| Parse | `src/profiles.rs` | 1 |
| Parse | `src/scan.rs` | 11 |
| Parse | `src/source_selection.rs` | 6 |
| Parse | `src/syntax_materializer/rows.rs` | 1 |
| Parse | `src/syntax_materializer/tests.rs` | 7 |
| Query | `src/adapters/cli/tests/graph.rs` | 17 |
| Query | `src/api/catalog.rs` | 9 |
| Query | `src/api/catalog_support.rs` | 1 |
| Query | `src/api/context.rs` | 16 |
| Query | `src/api/graph_read.rs` | 2 |
| Query | `src/protocol.rs` | 12 |
| Query | `src/search_index/tests.rs` | 7 |
| Storage | `src/adapters/cli/materialization_input.rs` | 2 |
| Storage | `src/api/execution_context.rs` | 1 |
| Storage | `src/api/materialization.rs` | 12 |
| Storage | `src/artifact_store.rs` | 10 |
| Storage | `src/db_writer/extensions.rs` | 2 |
| Storage | `src/db_writer/phase.rs` | 13 |
| Storage | `src/db_writer/rss.rs` | 2 |
| Storage | `src/db_writer/schema.rs` | 3 |
| Storage | `src/db_writer/tests.rs` | 10 |
| Storage | `src/db_writer/write.rs` | 2 |
| Storage | `src/execution/parallel.rs` | 4 |
| Storage | `src/execution/run.rs` | 8 |
| Storage | `src/materialization_worker.rs` | 9 |
| Storage | `src/staging_writer/accumulator.rs` | 4 |
| Storage | `src/staging_writer/spill.rs` | 7 |
| Storage | `src/staging_writer/tests.rs` | 11 |
| Storage | `src/storage/atomic.rs` | 1 |
| Storage | `src/storage/containment.rs` | 2 |
| Storage | `src/storage/managed.rs` | 1 |
| Storage | `src/storage/run_workspace.rs` | 5 |
| Storage | `src/storage/test_harness.rs` | 57 |
| Storage | `tests/copy_phase_process.rs` | 5 |
| Storage | `tests/generation_storage.rs` | 7 |
| Storage | `tests/restore_precollector.rs` | 2 |

Total: 928 test attributes in 104 files.
