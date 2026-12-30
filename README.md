# codebaseGraph

> Give coding agents a map before they touch the code.

![A highlighted route through a repository graph, with branches connecting related nodes.](docs/assets/codebasegraph-map.png)

[![crates.io](https://img.shields.io/crates/v/codebase-graph.svg)](https://crates.io/crates/codebase-graph)
[![CI](https://github.com/rabii-chaarani/codebaseGraph/actions/workflows/ci.yml/badge.svg)](https://github.com/rabii-chaarani/codebaseGraph/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**A local code graph for developers and AI coding agents.**

codebaseGraph indexes your repository with Tree-sitter. Search identifiers,
locate the syntax around a byte offset, or match a grammar pattern from the
CLI or an MCP client. The watcher refreshes the index as your code changes.

[Get started](#quick-start) · [See a query](#a-first-query) ·
[Connect your agent](#connect-an-mcp-client)

## A first query

After setup, try these commands in a Rust repository.

```bash
codebase-graph codebase-search --kind function_item --repo-root . --json
codebase-graph graph-query --language rust --query '(function_item name: (identifier) @name)' --repo-root . --json
```

Search returns indexed function nodes even when source files are offline.
The pattern captures function names from files that still match the index.
Check `complete` and `issues` before treating a query result as exhaustive.

## Quick start

The supported platform scope is the current stable macOS release on Apple
Silicon (ARM64) and Windows x86_64. Older macOS releases are not part of the
qualification matrix. Linux and Intel macOS are no longer supported.

For the v6 contract described here, build this checkout with Rust 1.90 or
newer. Check the version of any [published release](https://github.com/rabii-chaarani/codebaseGraph/releases)
before following the examples. The v5 interface is different.

```bash
cargo install --locked --path . --bin codebase-graph
```

In the repository you want to index, run the following commands.

```bash
codebase-graph install
codebase-graph check-health --repo-root . --json
```

Look for `format` equal to `syntax-v6`, a generation ID, and
`graph_readable` set to `true`. Check `freshness` and `diagnostics` before
relying on the snapshot. See the [release guide](docs/release.md) for
archive verification and platform qualification limits.

### What setup changes

`codebase-graph install` materializes the first graph, creates repository-local
configuration and runtime state under `.codebaseGraph/`, updates one marked
`codebaseGraph` block in `AGENTS.md` or `CLAUDE.md`, and registers Codex MCP by
default. Use `codebase-graph reinstall` only when setup state must be recreated;
unrelated MCP client entries are preserved.

Setup also installs the matching repository-local agent-loop hook by default.
Use `--agent-hooks none` to leave existing hook configuration untouched, or
select `codex`, `claude`, `github-copilot`, or `all`. The same option is
available on `reinstall` and `mcp install`.

## How it works

```mermaid
flowchart LR
    R[Source repository] --> G[Local graph and managed runtime]
    G --> C[codebase-graph CLI]
    G --> M[MCP tools]
    C --> U[Developer or coding agent]
    M --> U
    K[Optional curated knowledge<br/>knowledge/ source] --> W[k-wiki / .kwiki projection]
    W --> U
```

The graph and wiki are separate products with separate source and generated
state: `codebaseGraph` indexes source code, while `k-wiki` publishes curated
knowledge when you need durable concepts, decisions, or runbooks.
`.codebaseGraph/` is graph runtime state and `.kwiki/` is generated projection
state; do not edit either directory as source.

## Use the graph

| Goal | Command |
| --- | --- |
| Check health | `codebase-graph check-health --repo-root . --json` |
| Find a literal label | `codebase-graph codebase-search --label SampleService --repo-root . --json` |
| Locate the enclosing node | `codebase-graph codebase-context --path src/lib.rs --byte 20 --repo-root . --json` |
| Watch explicitly | `codebase-graph watch --repo-root . --debounce-ms 250` |
| Rebuild explicitly | `codebase-graph build --repo-root . --json` |

## Upgrading to v6

The syntax index replaces the v5 database. Stop old processes and preserve
a compatible backup before upgrading. A permitted build, install or managed
refresh rebuilds from source. Reads alone cannot migrate a repository.
See [migration and recovery](docs/troubleshooting.md#upgrading-an-existing-index).

Remove semantic layers, profiles and Cypher statements from scripts and
agent instructions. The change-impact and architecture tools have been
removed. Syntax matches describe source structure and cannot establish
which function a call resolves to. Rust consumers should use
`CodebaseGraphApi::execute_invocation` with an `OperationInvocation` and the
[syntax operation IDs and arguments](docs/mcp.md#available-graph-tools).
Replace old semantic request types and result decoders. Search and context
return `nodes` with path-bound IDs. Native queries return `matches`.

## Connect an MCP client

Setup registers Codex by default. To add or refresh registrations explicitly:

```bash
codebase-graph mcp install --client codex
codebase-graph mcp install --client all
```

Each local client starts its own stdio server. The servers share a repository
coordinator. Version 5 removes HTTP and the MCP daemon. **Upgrading from v4?**
Run `codebase-graph mcp migrate --dry-run` before registering clients.
Follow the [MCP upgrade guide](docs/mcp.md#upgrade-from-v4).

MCP registration and hook installation are independent. To manage hooks
without changing the MCP registration, use:

```bash
codebase-graph agent-hooks install --client all --verify
codebase-graph agent-hooks verify --client all
codebase-graph agent-hooks remove --client all
```

The `agent-hooks run` subcommand is the managed runtime entrypoint used by
client hook configuration; it reads one client event as JSON from standard
input and emits advisory context. It is not intended for interactive use.

### Agent-loop hooks

The local hook adapters connect Codex, Claude Code, GitHub Copilot CLI, and
Copilot in VS Code to the repository coordinator. They write only
project-local configuration:

| Client | Hook configuration |
| --- | --- |
| Codex | `.codex/hooks.json` |
| Claude Code | `.claude/settings.json` |
| GitHub Copilot CLI and VS Code | `.github/hooks/codebase-graph.json` |

On `SessionStart`, a hook checks graph health and reports the repository
identity and freshness. On a non-empty prompt, it requests up to five
literal syntax matches and supplies advisory context.

Hooks fail open within three seconds. An unavailable graph, a repository
mismatch, a malformed event, or a disabled host hook produces a
warning or no-op and never blocks the agent, writes to the graph, or triggers
a rebuild. The repository watcher remains responsible for refresh. Copilot's
cloud agent is intentionally unsupported; its wrapper exits successfully
without running.

For event payloads, trust/reload behavior, and recovery guidance, see
[Agent-loop hooks and MCP](docs/mcp.md) and [Hook troubleshooting](docs/troubleshooting.md).

The graph exposes these read-oriented tools:

| Tool | What it answers |
| --- | --- |
| `graph_health` | Which generation is active and how fresh is it? |
| `graph_search` | Which nodes match a keyword, kind, label or path? |
| `graph_context` | What encloses this byte, or which nodes surround a known node? |
| `graph_schema` | Which languages and node identity fields are available? |
| `graph_query_helpers` | What does a native query look like? |
| `graph_syntax` | Which node types does this grammar define? |
| `graph_query` | Which verified source spans match a Tree-sitter pattern? |

### Local-first safety

MCP uses local stdio. Native patterns are bounded and read-only. Register only trusted executables. See
[SECURITY.md](SECURITY.md) for the security boundary and reporting policy.

## Supported languages

The default parser profiles cover Python, Rust, Go, C, C++, Fortran, CSS, HTML,
JavaScript, JSX, TypeScript, TSX, and WebAssembly Text. Markdown and MDX are
skipped during discovery and rejected as explicit syntax languages. Use
`.codebaseGraphignore`, `--include`, `--exclude`, or the repository config to
tune discovery; Git discovery respects `.gitignore` by default.

## Add curated knowledge with k-wiki (optional)

Use `k-wiki` when generated code relationships are not enough and your team
needs curated, searchable repository knowledge:

```bash
k-wiki install
k-wiki mcp install --client codex
```

`knowledge/` is the authored source; `.kwiki/` is generated projection state.
The wiki is a separate MCP workflow and does not replace the code graph. Read
the [k-wiki guide](docs/k-wiki.md) for authoring, validation, publishing, and
registration details.

## Develop and contribute

Run the core checks from a checkout:

```bash
cargo fmt --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo build --locked --release --bin codebase-graph
```

See the [release process](docs/release.md) for packaging and CI policy. File
[issues](https://github.com/rabii-chaarani/codebaseGraph/issues) or open
[pull requests](https://github.com/rabii-chaarani/codebaseGraph/pulls).

## Recovery and further reading

If health is not ready, a client cannot connect, or a registration is stale,
start with the [troubleshooting guide](docs/troubleshooting.md) for status
checks, recovery actions, reinstall boundaries, and stale graph diagnostics.

- [MCP guide](docs/mcp.md) — client registration and transport choices
- [Hook troubleshooting](docs/troubleshooting.md) — hook trust, registration, and recovery checks
- [k-wiki guide](docs/k-wiki.md) — curated knowledge workflow
- [Release process](docs/release.md) — CI, packaging, and publishing
- [Security policy](SECURITY.md) — local-first boundary and disclosures
