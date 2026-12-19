---
description: How CLI, MCP, and embedded calls share one operation catalog, runtime resolution, storage recovery, and execution path.
resource: repository-architecture
tags:
- agents
- api
- architecture
- cli
- hooks
- mcp
- runtime
- storage
timestamp: 2026-09-23
title: Public Operations and Runtime Paths
type: architecture
---
# Public Operations and Runtime Paths

All Graph Runtime clients share one public operation path. Transport code translates and frames; product semantics live behind the Public API Facade.

## Canonical request path

```text
external input
  -> adapter-specific parsing
  -> typed public request
  -> CodebaseGraphApi facade
  -> CLI/embedded: local Unified API Core
  -> MCP: authenticated loopback route to repository owner
  -> owner Unified API Core
  -> operation descriptor resolution
  -> canonical request normalization and validation
  -> repository runtime resolution and storage recovery
  -> application service
  -> typed public response or public error
  -> compact presentation and transport framing
```

## Interfaces

| Interface | Adapter responsibility | Shared behavior |
| --- | --- | --- |
| CLI | Parse product commands, map command options, choose stable exit codes, and write human or machine output. | Calls public operations; does not own graph or storage semantics. |
| MCP stdio | Negotiate MCP messages and serve newline-delimited requests over standard streams. | Tool specifications derive from public operation metadata; the process routes repository operations to the elected owner. |
| Embedded Rust API | Accept typed operation requests and return typed or block-form results. | Enters directly at the Public API Facade. |


## Agent-loop hook path

The hook adapter translates host events into bounded health and search calls to the private coordinator. It does not require a running MCP client.

## Local MCP sessions

Local clients launch `codebase-graph mcp start`. Each process has independent stdio streams and an rmcp session. Repository graph ownership is shared across sessions.

## Repository coordinator path

For a given repository storage root or Direct destination pair, one MCP process acquires `coordinator.lock` and owns the Public API Core. It accepts a versioned, length-bounded JSON frame over loopback and authenticates every request with the capability token stored in mode-0600 `coordinator.json`. The owner overwrites the invocation's repository selector with its canonical configured selector before execution.

Follower MCP processes do not resolve and open Ladybug databases. They retain only the coordinator route and reconnect once after failure. A one-second monitor initiates deterministic election when the endpoint disappears; operating-system lock release provides takeover within five seconds.

Health responses are produced by the owner and attach coordinator PID, endpoint, refresh ownership, memory limits, worker PID, pending state, high-water marks, spill bytes, and last no-op or error information.

## Operation registry

The Unified API Core registers product operations in one authoritative catalog. Operation identifiers, request schemas, handler dispatch, output metadata, and MCP tool generation therefore evolve together. A transport must not maintain a parallel list of product behavior.

## Repository runtime resolution

Every repository-scoped operation resolves one `RepoRuntime`: source root, configuration, manifest context, and either a managed storage-v2 root or explicit Direct-mode database and manifest paths.

Managed reads resolve `active.json` and lease its generation for the entire operation. Direct reads recover any interrupted paired publication before opening their destinations. Runtime entry also recovers abandoned managed runs and retries pending retirement.

Config schema v3 supplies a managed `storage_root`, refresh policy and backend, and bounded materialization defaults: 768 MiB worker RSS, 384 MiB Rust working state, 32 MiB spill chunks, and parallelism two. Schema-v2 remains readable and receives these defaults. Retired semantic-enrichment keys are ignored as unknown JSON fields and are omitted from newly serialized configuration. Schema-v1 deserialization remains available for reads, but the resolved runtime is not writable until explicit reinstall.

## Removed semantic-enrichment options

The retired enrichment interfaces are removed from Rust request types, CLI parsers, internal options, and serialized output. Rust consumers must remove `semantic_enrichment` and `semantic_provider_mode` from request struct construction. Scripts must remove `--no-semantic-enrichment` and `--semantic-provider-mode` (including its value); these flags now produce ordinary unknown-option errors.

Existing JSON requests and configuration files remain readable: their retired keys are ignored by the existing Serde unknown-field behavior, regardless of the old value. There is no enrichment-specific compatibility shim or provider-mode validation. No graph rebuild, reinstall, storage migration, or digest/schema-version change is required. Existing files are not rewritten merely by reading them; normal configuration writes omit the removed fields. The `semantic` graph-search/context layer is still supported.

## Graph read path

Health, schema, helper catalogs, architecture catalogs, search, context, and raw query operations dispatch from the owner core to the Graph Read Service. The repository coordinator allows overlapping health, search, context and query calls from MCP and hooks. Each native reader gets its own connection to the current database. The owner keeps only a weak reference between calls. Legacy FTS extension loading uses separate serialized handles. Other operations enter exclusively. Search uses a generation-owned disk BM25 sidecar when backend metadata is present; older generations fall back to native Ladybug FTS. Both paths apply deterministic lexical/entity ranking. Context expands selected relationship profiles. Raw statements are parameterized, single-statement, read-only, and result-bounded.

Health reports storage format, writability, active generation, reused and rebuilt artifacts, pending runs, cleanup status, physical/logical database sizes, and refresh ownership/coalescing/no-op state.

## Lifecycle and refresh paths

Repository installation, reinstallation, client registration, and removal are coordinated by the Repository Lifecycle Service. Continuous or one-shot refresh is coordinated by the Repository Refresh Service, which invokes the same Materialization API used by explicit builds. MCP refresh and explicit coordinator builds execute in one isolated Materialization Worker; standalone CLI builds use the same canonical pipeline directly. Under the default `leader` policy, one cross-process lock holder owns the watcher and followers remain read-only standbys; `off` starts MCP without refresh. Refresh-only materialization may return `database_written = false` after the writer lock proves the active generation already consumed the change.

For schema-v1 state, search, context, query, and health remain available. Build, watch, refresh, and install return `legacy_storage_requires_reinstall`. Reinstall moves the legacy state without copying it, restores it after any pre-activation failure, and deletes it immediately after successful v2 activation and validation; there is no grace-period copy.

## Failure boundaries

- Request-shape and operation-rule violations fail during preparation.
- Repository selection and storage-format failures fail during runtime resolution.
- A failed candidate build, memory-budget termination, coordinator death, orphan-worker reap, or publication failure preserves the active generation.
- Migration verifies v4 ownership before retiring a supervised service.
- Structured memory failures report the phase, configured limit, accounted bytes, and observed RSS.
- Cleanup errors are reported separately and never hide the primary build error.
- Application failures are translated once into stable public errors.
- CLI exit codes and MCP protocol errors are framing choices at the edge, not distinct product errors.
- Query validation blocks mutation before the Graph Store is invoked.

## Adding or changing an operation

Update the public contracts and authoritative registry first, keep the handler transport-neutral, then let CLI/MCP adapters translate to it. Verify the operation through the facade and at least one transport contract. Storage lifecycle changes must preserve [Graph Storage Lifecycle and Recovery](./graph-storage-lifecycle.md). If responsibility or dependency direction changes, update Scryer and this architecture set together.

Related: [Graph Runtime](./graph-runtime.md), [Materialization Pipeline](./materialization-pipeline.md), [Graph Storage Lifecycle and Recovery](./graph-storage-lifecycle.md), and [Architecture Invariants](./invariants.md).