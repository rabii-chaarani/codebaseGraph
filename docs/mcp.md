# MCP integration

## Connect a local MCP client

Run these commands from an installed repository. Choose a specific client or
use `all` for the supported local clients.

```bash
codebase-graph mcp install --client codex
codebase-graph mcp install --client all
```

For manual registration set the command to the absolute path of the trusted
`codebase-graph` binary. Use these arguments, replacing the example path.

```json
["mcp", "start", "--config", "/work/project/.codebaseGraph/config.json"]
```

Each client owns its subprocess and closes stdin to disconnect. Multiple local
processes share a private repository coordinator. It owns graph access and
refresh. Keep diagnostics on stderr and reserve stdout for protocol messages.

## Parallel repository reads

MCP and hooks share the repository owner's queue. Health, search, context
and read-only query requests can overlap. A waiting mutation blocks later
reads until earlier work drains and the mutation finishes. Background
refresh can build a replacement while readers use the active generation.
Publication waits for coordinated reads to release their storage leases.
Standalone commands and embedded API calls bypass this scheduler.

The optional top-level `query_execution` object in the repository config
accepts these defaults. Restart all clients for the repository to replace the
owner after editing the settings.

```json
{
  "query_execution": {
    "max_concurrent_reads": 4,
    "max_queued_requests": 16,
    "max_queued_bytes": 33554432,
    "queue_timeout_ms": 5000,
    "threads_per_read": 1
  }
}
```

Choose 1–8 active reads, 0–20 waiting requests, 1–67108864 queued bytes,
1–30000 ms of queue time and 1–4 native threads per read. Queue bytes cover
serialized invocations and operation names. To restore immediate rejection
during any active operation, set the read limit to 1 and queue count to 0.
A full or expired queue returns retryable `graph_busy` while the caller's
deadline still permits a reply. The MCP budget is 120 seconds including
local waits. Hook calls retain their shorter deadline of at most 900 ms.
Cancellation interrupts the affected native connection on a best-effort
basis. Running work retains its slot until it exits.

Inspect structured health output under `query_execution` for limits, active
and queued work, queued bytes, live shared handles and owner-lifetime counts.
Completed work includes operations that finished after cancellation. Queue
wait and execution p50 and p95 use the latest 256 samples in milliseconds.
The health call itself occupies one slot. Fewer active reads can reduce
resident memory on constrained hosts.

## Upgrade from v4

Version 5 removes `mcp daemon`, `mcp http`, `--mcp-transport`, daemon port
selection, HTTP session and authentication options, and HTTP library APIs.
There is no HTTP or SSE endpoint. Remote-only clients including Copilot Studio
cannot launch a local stdio process and are skipped by aggregate installation.
The separate Knowledge Wiki preview is unaffected.

1. Close clients. Keep the v4 binary for recovery. Stop any manually launched
   v4 servers. From the trusted repository run the v5 executable with
   `codebase-graph mcp migrate --dry-run`. Check the files and service listed.
2. Include nonstandard locations with `--client-config CLIENT PATH` on both
   the dry run and the actual migration. Resolve customized entries manually.
   Keep unrelated servers intact. Verify that the old URL belongs to this
   repository before changing a shared file.
3. Run `codebase-graph mcp migrate`. The command checks the stdio handshake
   and tool list, backs up files beside the originals, converts recognized
   registrations, and retires the verified v4 service. A repeat run with
   no legacy HTTP configuration reports no change.
4. Reload the client and call `graph_health`. For manually configured hosts,
   replace the URL with the command above. If the executable moved, inspect
   the old command before removing a conflicting entry and registering again.

If publication fails, migration attempts to restore earlier files. Check the
reported rollback errors and backup paths. To revert, close clients, preserve
any newer edits, and restore the matching `.v4-*.bak` files to their original
names. If service retirement began, check the supervisor and use v4 to
reinstall the service and verify its status. Restoring files alone cannot
restart a service. Remove sensitive backups once recovery is unnecessary.

## Protocol changes

The official Rust SDK `rmcp` 3.16.0 handles framing, negotiation, validation
and protocol errors. Use newline-delimited UTF-8 JSON-RPC messages. Clients
using Content-Length framing or abbreviated initialization should update.
Send `initialize` with a supported protocol version (for example
`2025-11-25`), `capabilities` and `clientInfo` containing name and version.
Wait for the result, then send `notifications/initialized` before listing
or calling tools. Clients should handle standard JSON-RPC errors separately
from tool results with `isError`. Avoid depending on exact error strings.
Building from source requires Rust 1.90 or newer and the committed lockfile.

## Available graph tools

Once connected, an MCP client can call these read-oriented graph tools:

| Tool | Purpose |
| --- | --- |
| `graph_health` | Check database and manifest health. |
| `graph_search` | Find graph entities with compact context. |
| `graph_change_impact` | Which related symbols and evidence should I inspect before editing a symbol? |
| `graph_context` | Retrieve definitions, dependencies, call graphs, docs, runtime, or change impact. |
| `graph_schema` | Inspect the ontology and indexes. |
| `graph_query_helpers` | Discover named query helpers. |
| `graph_syntax` | Inspect syntax information for source code. |
| `graph_architecture_queries` | Discover architecture-oriented queries. |
| `graph_query` | Execute one bounded, read-only graph statement. |

`graph_query` rejects write-like graph statements. Use the schema and query
helper tools to discover the supported read model before composing a raw query.

## Agent-loop hooks

codebaseGraph has two related but independent integrations:

- MCP registration makes graph tools available to a client.
- Agent-loop hooks add bounded graph context at lifecycle and prompt events.

Hooks call the repository coordinator directly with bounded deadlines.
They do not start an MCP client or trigger a rebuild.

### Installation

Repository setup enables the matching local hook by default:

```bash
codebase-graph install --agent-hooks auto
codebase-graph reinstall --agent-hooks all
codebase-graph mcp install --client codex --agent-hooks codex
```

`auto` maps Codex to `codex`, Claude Code (including `claude-project`) to
`claude`, and GitHub Copilot to `github-copilot`. `all` installs Codex, Claude
Code, and GitHub Copilot hooks. `none` leaves existing hook files unchanged.
Other MCP clients report `not_applicable` and are not modified.

Install and lifecycle responses include an `agent_hooks` result with each
client's action, target path, verification status, reload guidance, and trust
status. This makes a successful MCP registration distinguishable from a hook
that was skipped, not applicable, or left untouched by `none`.

Manage hooks independently from MCP registration:

```bash
codebase-graph agent-hooks install --client <codex|claude|github-copilot|all>
codebase-graph agent-hooks remove --client <client|all>
codebase-graph agent-hooks verify --client <client|all>
```

Add `--config <path>` when a client uses a non-default project configuration.
Use `--dry-run` to inspect the planned merge without changing files and
`--verify` after installation to validate the rendered configuration and
managed command. `agent-hooks run --client <client> --config <path>` is the
runtime entrypoint called by a generated hook; it reads one JSON event from
stdin and writes the client-native advisory response to stdout.

### Project files

The installer preserves unrelated configuration and owns only its marked
handlers. Reinstalling is idempotent, and removal deletes only handlers
managed by codebaseGraph. Managed commands carry the stable
`--managed-id codebase-graph-v1` marker, so unrelated handlers remain intact:

| Client | Project file |
| --- | --- |
| Codex | `.codex/hooks.json` |
| Claude Code | `.claude/settings.json` |
| GitHub Copilot CLI and VS Code | `.github/hooks/codebase-graph.json` |

Project-local hook files require the client or workspace to be trusted. The
installer reports trust and reload guidance but does not bypass host policy.
Restart or reload the client after changing hooks when that client does not
watch its project settings automatically.

### Event behavior

`SessionStart` checks `graph_health` and reports repository identity, graph
freshness, and the guidance to use graph tools. Every non-empty
`UserPromptSubmit` checks health, then performs a semantic `graph_search` with
slim results, one context level, and a limit of five matches. Context is
labelled advisory; an overdue, pending, or unknown graph is not presented as
current.

The hook bridge accepts the native Codex, Claude, Copilot CLI, and VS Code
event envelopes. It bounds prompt input to 4 KiB, event input to 1 MiB, and
injected context to 6,000 Unicode-safe characters. It retries one retryable
startup failure only when the three-second total deadline permits it. Raw
prompts and transcripts are never persisted.

Copilot's local CLI and VS Code hooks may use a short-lived session record under
`.codebaseGraph/agent-hooks/sessions/`. A record contains only a prompt hash,
bounded graph result, delivery state, and timestamp; entries older than 24
hours are removed. Copilot cloud agent events are detected and no-op
successfully.

The watcher owns graph refresh. Hooks do not add a post-edit rebuild or a
forced stop action. Call `graph_change_impact` to inspect likely impact. Use
`graph_context` for callers, dependencies, runtime paths, or documentation.

### Output and failure policy

Hook output is advisory and client-native. Health or graph transport failures,
repository identity mismatches, malformed events, unavailable binaries, and
stale configuration produce a concise warning or empty context and exit
successfully. A hook must never approve a permission, deny a tool, block the
agent, or silently use a graph belonging to another repository.

For repair steps, see [Hook troubleshooting](troubleshooting.md). For the
shared coordinator and request path, see [Public Operations and Runtime Paths](../knowledge/architecture/operation-paths.md)
and [Graph Runtime Architecture](../knowledge/architecture/graph-runtime.md).

## Inspecting a proposed symbol change

Call `graph_change_impact` with a search query or a node pair from `graph_search`. For example, these are two alternative `tools/call` parameter objects.

```json
{"name":"graph_change_impact","arguments":{"query":"calculate_invoice_total","limit":1,"context_limit":6}}
```

```json
{"name":"graph_change_impact","arguments":{"node_id":"<id from graph_search>","node_type":"Function","max_depth":1,"output_format":"json","include_structured_content":true}}
```

Query mode returns `results` with context per match. A node pair returns `context` for that node. The tool fixes the semantic layer and the `change_impact` profile, so omit `layer` and `profile`. On older servers call `graph_context` with those two settings explicitly.

The walk follows incoming and outgoing edges up to three hops by default. Inspect direction and relation to distinguish callers from callees and supporting evidence. Results depend on the indexed graph and row limits (three matches and three context rows by default). An empty result cannot establish that an edit is safe. This tool does not read Git diffs.
