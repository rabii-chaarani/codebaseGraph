# codebaseGraph

![A highlighted route through a repository graph, with branches connecting related nodes.](docs/assets/codebasegraph-map.png)

[![crates.io](https://img.shields.io/crates/v/codebase-graph.svg)](https://crates.io/crates/codebase-graph)
[![CI](https://github.com/rabii-chaarani/codebaseGraph/actions/workflows/ci.yml/badge.svg)](https://github.com/rabii-chaarani/codebaseGraph/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

codebaseGraph helps your coding agent find where a function is defined, what
calls it, and which files a change might affect. It indexes your code on your
computer and keeps the index up to date while your agent is connected.

[Connect your agent](#connect-your-coding-agent) · [What to ask](#what-to-ask-your-agent)

## Install codebaseGraph

**Upgrading to v6?** Close older clients and back up your existing index
before you [rebuild it from source](docs/troubleshooting.md#upgrading-an-existing-index).

Download the `.tar.gz` file for your computer from
[GitHub Releases](https://github.com/rabii-chaarani/codebaseGraph/releases).
Extract the archive and open a terminal in that folder.

- On a **Mac with Apple silicon** running the latest stable macOS, use
  `macos-arm64` and run `./install.sh`.
- On **Windows 11** (x64), use `windows-x86_64`. Run `.\install.ps1` in
  PowerShell. If PowerShell blocks the installer, check your
  [script execution policy](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_execution_policies).

Both installers use the `.local/bin` folder in your home directory. If your
terminal can't find `codebase-graph`, add that folder to your `PATH`.

To build from source, run `cargo install codebase-graph`. You'll need Rust
1.90 or newer and a C compiler. On Windows,
check the [build requirements](docs/release.md#windows-cargo-source-installs).

## Connect your coding agent

Upgrading from v4? Follow the [upgrade guide](docs/mcp.md#upgrade-from-v4) first.

Setup saves the index in `.codebaseGraph/`, adds instructions to `AGENTS.md`
or `CLAUDE.md`, and registers codebaseGraph as a tool your agent can use.

It also installs a hook that searches for relevant code when you send a
prompt. Add `--agent-hooks none` to leave your hook settings unchanged.

Open a terminal in the root folder of a Git repository you trust. Run the
command for your agent.

| Agent | Command |
| --- | --- |
| Codex | `codebase-graph install` |
| Claude Code | `codebase-graph install --mcp-client claude` |
| GitHub Copilot in VS Code | `codebase-graph install --mcp-client github-copilot` |

### Check the connection

Restart your agent or reload VS Code. In the same project, try this prompt.

> Use the `graph_health` tool from codebaseGraph. Can you read the index?
> Is it up to date?

If the agent can read the index and it's up to date, you're ready.
Otherwise, run this check from your project folder.

```sh
codebase-graph check-health --repo-root . --json
```

Look for `graph_readable` set to `true` and `freshness` set to
`indexed_sources_match`. If the check fails or the agent still can't
connect, follow the [troubleshooting guide](docs/troubleshooting.md).

## What to ask your agent

Try these questions with a feature or function from your project.

- Where does this app check a user's password? Show me the file and function.
- Which functions call `calculate_invoice_total`?
- If I change how we round invoice totals, which tests should I run?

The index can miss connections. Ask your agent to check the source code
before making changes.

Searches run on your computer. Depending on your settings, your agent may
send results to its model provider.

## Supported languages

C, C++, CSS, Fortran, Go, HTML, JavaScript, JSX, Python, Rust,
TypeScript, TSX, and WebAssembly Text.

## Further reading

- [Connect other agents and configure hooks](docs/mcp.md)
- [Explore the available tools](docs/mcp.md#available-graph-tools)
- [Create a searchable project wiki with k-wiki](docs/k-wiki.md)
- [Report a security issue privately](SECURITY.md)
- [Read about the checks for pull requests](docs/release.md#ci),
  [open an issue](https://github.com/rabii-chaarani/codebaseGraph/issues), or
  [submit a pull request](https://github.com/rabii-chaarani/codebaseGraph/pulls).
