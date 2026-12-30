# Troubleshooting

Use this guide when setup, graph freshness, or an MCP connection is not
working as expected. Start with the least invasive checks, then follow the
matching symptom below.

## Start with graph health

Run `codebase-graph check-health --repo-root .` in the repository. Check that
your client launches the intended binary and passes the absolute config path.
For v4 registrations, follow the [upgrade guide](mcp.md#upgrade-from-v4).
See the [security policy](../SECURITY.md) before trusting a new project.

## Fix the symptom

| Symptom | Action |
| --- | --- |
| `migration_required` | Rebuild from source under the normal repository writer permissions. |
| `complete: false` | Inspect `issues`, restore missing or unreadable source, then refresh before repeating the native query. |
| Stale node ID | Repeat the search and use the entire returned ID for context. |
| Stale graph | Check graph health and the refresh policy, then retry after refresh. |
| MCP HTTP transport error | Migrate the v4 registration to stdio and reload the host. |
| Broken setup state | Run `codebase-graph reinstall` to recreate `.codebaseGraph/` and refresh the selected registration. |
| Broken client configuration only | Run `codebase-graph mcp install --client <client> --verify`. |
| Binary not found | Ensure the native `codebase-graph` binary is on `PATH`. |
| Expected file is missing from the graph | Check `.gitignore`, `.codebaseGraphignore`, configured include/exclude rules, and whether the path is binary, vendor, cache, virtualenv, build, dist, `.codebase_graph`, or `.codebaseGraph`. |
| Repository lock error | Stop other graph build, install, or MCP processes using the same repository state, then retry. |

## Upgrading an existing index

Close older clients and preserve an independent backup before migrating.
Run `codebase-graph build --repo-root . --json` and check
`codebase-graph check-health --repo-root . --json`. A supported installation
is rebuilt from source. Allow enough space for both generations. Keep files
with unknown ownership and material still protected by readers in place.

If a build fails, restore source access or free space elsewhere and retry
the authorized build. Leave transaction journals and locks intact for
recovery. If an older process cannot be ruled out, cleanup can stay pending.
To roll back, use the previous binary with an intact compatible backup or
rebuild in a separate destination. There is no in-place downgrade.

## Refresh versus reinstall

The managed MCP service refreshes the graph automatically while it is running.
Do not rerun `install` just to refresh a graph. Use an explicit foreground
watcher or a manual full rebuild when needed:

```bash
codebase-graph watch --repo-root . --debounce-ms 250
codebase-graph build --repo-root . --mode full --parallel --progress --json
```

Use `codebase-graph reinstall` only when setup state must be recreated. It
recreates `.codebaseGraph/` and refreshes the selected registration; it is not
the ordinary graph-refresh command.

## If the first checks do not resolve the issue

Keep the output from `check-health` and the client error when reporting the problem.
Then consult the [MCP guide](mcp.md) for transport and registration
diagnosis, or return to the [README](../README.md) for the supported setup
paths.

## Agent-loop hooks

Agent-loop hooks are deliberately advisory. A hook failure should not stop an
agent from working; use the checks below to restore graph context when it is
missing.

### Check the generated configuration

Start with a read-only verification:

```bash
codebase-graph agent-hooks verify --client all
```

If a project file is malformed or truncated, restore the file's valid JSON
shape, preserve unrelated settings, and reinstall only the managed entries:

```bash
codebase-graph agent-hooks install --client <client> --verify
```

The generated files are `.codex/hooks.json`, `.claude/settings.json`, and
`.github/hooks/codebase-graph.json`. Do not copy a project hook file into a
user-level configuration file: hosts may merge both layers and run handlers
twice. Inspect the generated command for the stable
`--managed-id codebase-graph-v1` marker, and remove only codebaseGraph's
managed entries with:

```bash
codebase-graph agent-hooks remove --client <client>
```

### The hook cannot find the binary

The generated command must resolve the installed `codebase-graph` executable.
Check the client environment and shell `PATH`, then rerun verification. A
missing executable is a successful no-op from the hook's point of view, so MCP
registration and direct graph commands remain usable while the path is fixed.

### The graph is unavailable or stale

Run `codebase-graph check-health --repo-root .` in the project.

The hook reports health or freshness uncertainty and exits successfully. The
managed watcher refreshes the graph after source changes. Use an explicit
`build --mode full` only when a manual rebuild is intentional.

### The hook reports a repository mismatch

Hooks resolve identity from the repository's fixed
`.codebaseGraph/config.json`. Confirm the client starts in the repository that
owns that file and that its repository root matches the checkout. An
identity mismatch is fail-open: the hook returns a warning rather than using
another repository's graph.

### Nothing appears in the prompt

Check, in order:

1. The client or workspace trusts project hooks.
2. The host has not disabled lifecycle hooks through policy or settings.
3. The generated project file is valid JSON and contains the managed command.
4. The client has been restarted or reloaded after installation.
5. `agent-hooks verify` reports the expected client and path.

An empty prompt intentionally produces no search. A non-empty prompt can still
produce no context when the graph is unavailable, the input exceeds the bounded
limit, or no literal matches exist.

### Copilot-specific behavior

GitHub Copilot CLI and VS Code use the project hook file at
`.github/hooks/codebase-graph.json`. Local Copilot delivery may use the bounded
session cache under `.codebaseGraph/agent-hooks/sessions/`; it never stores raw
prompts. A cloud-agent invocation is intentionally a successful no-op because
the local repository coordinator is not available there.
