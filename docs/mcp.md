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
Cancellation is cooperative. Running work retains its slot until it exits.

## Upgrade from v4

Version 5 removes `mcp daemon`, `mcp http`, `--mcp-transport`, daemon port
selection, HTTP session and authentication options, and HTTP library APIs.
There is no HTTP or SSE endpoint. Remote-only clients including Copilot Studio
cannot launch a local stdio process and are skipped by aggregate installation.
The separate Knowledge Wiki preview is unaffected.

1. Close clients. Keep the v4 binary for recovery. Stop any manually launched
   v4 servers. From the trusted repository run the updated executable with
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

The seven v6 syntax tools remain available alongside request-scoped semantic reads. For Rust, pass the operation ID to
`CodebaseGraphApi::execute_invocation` and supply the same argument object
in `OperationInvocation.arguments`. Set the repository selector and output
format on the invocation.

| MCP tool | Rust operation ID | Arguments and result |
| --- | --- | --- |
| `graph_health` | `health` | No arguments. Inspect format, generation, freshness, diagnostics and pending migration. |
| `graph_schema` | `schema` | No arguments. List languages, identity fields and coordinate conventions. |
| `graph_syntax` | `syntax` | Supply `language` for grammar node types. |
| `graph_query_helpers` | `query-helpers` | No arguments. Get an example and pattern size limit. |
| `graph_search` | `search` | Supply at least one of `query`, `label`, `kind`, `path`. Search is literal and case-sensitive. The last three filters are exact. |
| `graph_context` | `context` | Supply `path` and `byte`, or a `node_id` with optional `relation` of `current`, `parent`, `ancestors`, `children` or `siblings`. |
| `graph_references` | `references` | Find bare uses of a selected declaration within an explicit `scope`. |
| `graph_resolve` | `resolve` | Supply `node_id` or `path` and `byte` to locate an indexed lexical definition. |
| `graph_calls` | `calls` | Select a function declaration or its name with `node_id` or `path` and `byte`. Follow direct outgoing or scoped incoming calls. |
| `graph_impact` | `impact` | Follow incoming calls within `scope` and list each potential caller once at its shortest observed distance. |
| `graph_query` | `query` | Supply `language` and a native Tree-sitter `query`. Optionally restrict to a repository-relative `path`. |

Search, context and query accept `limit` from 1 to 1000. Search and context
read a snapshot offline. Byte offsets start at zero and exclude the end
position. Lines start at one. Native queries verify source bytes and report
unavailable or changed files in `issues` with `complete: false`.

Remove calls to `graph_change_impact` and `graph_architecture_queries`.
Remove `layer`, `profile`, `node_type` and Cypher `statement` arguments from
clients. These requests fail in v6. Reload tool schemas after upgrading.

### Resolving a binding

Pass the ID of a bare identifier from graph_search or locate a use directly, for example
`{"path":"app.py","byte":42}`. The byte offset counts UTF-8 bytes starting at zero.
Inspect `status`, `complete`, `generation`, `files_examined` and `evidence`. A resolved
`definition` includes the path, tree key, ordinal and location. Use that ID with graph_context.
The answer describes the indexed generation. Check graph_health separately for freshness.

Python handles plain function names, parameters, simple assignments and a single explicit
module-level import from a repository-root module or package, including an alias.
Complex scopes, dynamic dispatch, competing declarations and incomplete names may prevent
resolution. Uncertain answers have no confirmed definition. The resolver never executes
project code or saves semantic results.

TypeScript supports function declarations, simple parameters, block locals and
a single named value per relative import, including an alias. For example,
`import { run as start } from "./task"` requires a unique indexed sibling
`task.ts` or `task/index.ts` with a direct named function export. Type-only
imports, default exports and ambiguous modifier spacing are unsupported.

JavaScript and TSX support simple function declarations, parameters, lexical
locals and relative named imports such as `import { run as start } from "./task"`.
The extensionless path must identify one sibling or directory index with the
same profile (`.js` or `.tsx`). JSX expression containers are searched. Tag names
are excluded. Destructured parameters cannot prove a direct call.

Rust supports free functions, simple parameters and `let` names after their
initializer. In `src/lib.rs` or `src/main.rs`, `mod auth;` and
`use crate::auth::validate as check;` can reach a direct public function
in either `src/auth.rs` or `src/auth/mod.rs` when exactly one is indexed.
The resolver does not expand macros, evaluate attributes or consult Cargo.

Go, C and C++ resolve simple parameters and local declarations and trace
direct calls to free functions defined in the same file. C and C++ require
a visible definition before the call. Complex declarators, overloads,
methods, conditional scopes and function literals can produce partial
results. The resolver does not process includes or load other packages.

Fortran follows top-level functions, subroutines and named programs within
one source file. Names compare without ASCII case distinctions. Simple dummy
arguments and local declarations take precedence over calls. Array syntax,
implicit intrinsics, module association and internal procedures can prevent proof.

WebAssembly text supports named module functions and named parameter and local
operands. Both folded and flat `call` instructions can identify a target.
Numeric indices and indirect calls produce partial results.

HTML resolves literal IDs within one document. Supported uses include local
fragments on links and areas when no `base href` is present, single IDs in label and output `for`, input
`list`, and `aria-labelledby`, `aria-describedby`, `aria-controls` or
`aria-activedescendant`. CSS links the first custom property in `var()` to
a declaration in the same file, including nested uses in fallbacks. Names
are case-sensitive and must have complete ASCII previews. CSS supports
letters, digits, underscores and hyphens after `--`. Duplicate targets are
ambiguous. These are static references only. They do not model the live
DOM or CSS cascade and do not create calls or impact edges.

### Following function calls

For a supported function declaration, use graph_calls with `direction` set to
`outgoing` (default). Supply `depth` from 1 to 5 (default 1), `max_files` from
1 to 50 (default 50) and `limit` from 1 to 1000 (default 50). Each edge
identifies a caller, a call site, a callee, evidence and the traversal depth.
Multiple sites may reach the same function. Each function expands at most once.
Check `complete` and `issues` for unsupported calls and resource limits.
Completeness applies only to the requested depth and the indexed generation.
Decoded files are reused during this request and released afterwards.

### Estimating impact

Pass the same target, scope and limits as incoming calls and omit direction.
`affected` excludes the selected function even in a cycle. Check `edges` for
individual call sites and `complete` for gaps. A caller may be affected by
a change. The result cannot predict whether the change will break it.

### Finding references and callers

Select the declaration with a node ID or path and byte. Pass `scope` to
graph_references or set `direction` to `incoming` on graph_calls and supply
the same scope. Use a repository-relative indexed file or directory such as
`src`, or `.` for the repository. Scope restricts reported uses. The selected
declaration and explicit import targets can be outside it and count against
the same file cap. Outgoing calls do not accept a scope.

References return verified bare uses under `references`. Declaration and import
clauses are excluded. Incoming edges require a direct call in a proven enclosing
function. Results describe the supported static language subsets. Use the reported
issues, truncated flag and completeness when coverage is partial. No reverse index is saved.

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
`UserPromptSubmit` checks health and sends the prompt as a literal
`graph_search` query with a limit of five. Matches are advisory. Check
freshness before using a result.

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
forced stop action. Use `graph_context` to inspect parent and sibling nodes.

### Output and failure policy

Hook output is advisory and client-native. Health or graph transport failures,
repository identity mismatches, malformed events, unavailable binaries, and
stale configuration produce a concise warning or empty context and exit
successfully. A hook must never approve a permission, deny a tool, block the
agent, or silently use a graph belonging to another repository.

For repair steps, see [Hook troubleshooting](troubleshooting.md).

## Inspecting a proposed symbol change

Send the following `tools/call` parameters to find a function name.

```json
{"name":"graph_search","arguments":{"label":"calculate_invoice_total","limit":3,"include_structured_content":true}}
```

Copy an entire `nodes[].id` object into `node_id` and request
`graph_context` with `relation` set to `parent`. The ID combines `path`,
`tree_key` and `ordinal`. Search again after a file changes or moves.
To capture Rust function declarations directly, use a native pattern.

```json
{"name":"graph_query","arguments":{"language":"rust","query":"(function_item name: (identifier) @name)","include_structured_content":true}}
```

Review the captured spans in source. Syntax alone cannot establish runtime
behavior or the impact of a proposed change.
