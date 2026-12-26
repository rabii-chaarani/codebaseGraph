# Security Policy

## Supported Versions

Security fixes are prepared against the current `main` branch and included in the next package release.

## Reporting a Vulnerability

Report suspected vulnerabilities privately through GitHub security advisories or private vulnerability reporting for this repository. Do not open a public issue for exploitable behavior, dependency vulnerabilities with an available proof of concept, credential exposure, or a bypass of the read-only MCP/query contract.

Include:

- affected version or commit
- reproduction steps
- expected impact
- relevant logs or proof of concept
- whether the report can be disclosed publicly after a fix is available

Maintainers should acknowledge reports within 7 days, triage severity, and coordinate disclosure timing with the reporter.

## Security Scope

The production security boundary is local-first:

- The stdio MCP transport is intended for local MCP clients.
- Each local client launches one stdio process with the permissions of its user. Only register a trusted executable and repository. Treat client configuration and migration backups as sensitive.
- Version 5 removes `--allow-remote`, the MCP HTTP listener and the bearer-token option. The authenticated loopback coordinator is private to local graph processes. Never publish its address or credentials.
- `graph_query` is intended to remain read-only. Do not relax query restrictions without a parser-level read-only proof or an explicit safe-procedure allowlist.
- The Knowledge Wiki preview server is localhost-only. Remote binding requires a separate security design and is not enabled by a command-line override.
- Knowledge Wiki authoring is limited to typed bundle/page operations beneath configured OKF roots. It must reject traversal, absolute paths, escaping symlinks, stale revisions, and arbitrary repository-file targets.
- OKF Markdown, HTML, links, YAML, and SVG are untrusted input. Rendered output must be sanitized and public diagnostics must not expose absolute paths, source contents, secrets, or raw parser failures.

Dependency vulnerability scanning runs in hosted CI and release workflows. Local setup commands must not call external advisory services implicitly.
