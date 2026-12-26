pub(in crate::adapters::cli) fn graph_health_help() -> &'static str {
    "codebase-graph check-health\n\nUSAGE:\n  codebase-graph check-health [--repo-root <path>] [--config <path>] [--db <path>] [--manifest <path>] [--confirm-legacy-quiescence] [--json]\n\nOPTIONS:\n  --repo-root <path>        Repository root override; auto-detected when omitted\n  --config <path>           Setup config path; defaults to .codebaseGraph/config.json\n  --db <path>               Ladybug database path override\n  --manifest <path>         Manifest path override\n  --confirm-legacy-quiescence  Confirm all old daemons/helpers were stopped and upgraded before this maintenance request; does not replace ownership checks\n  --json                    Emit JSON output"
}

pub(in crate::adapters::cli) fn graph_schema_help() -> &'static str {
    "codebase-graph schema\n\nUSAGE:\n  codebase-graph schema [--format json|block] [--json] [--pretty]\n\nOPTIONS:\n  --format <format>         block or json; defaults to block\n  --json                    Emit compact JSON output\n  --pretty                  Pretty-print JSON output"
}

pub(in crate::adapters::cli) fn graph_syntax_help() -> &'static str {
    "codebase-graph syntax\n\nUSAGE:\n  codebase-graph syntax <language> [--format json|block] [--json] [--pretty]\n\nOPTIONS:\n  <language>                 One of c, cpp, css, fortran, go, html, javascript, markdown, python, rust, tsx, typescript, or webassembly\n  --format <format>         block or json; defaults to block\n  --json                    Emit compact JSON output\n  --pretty                  Pretty-print JSON output"
}

pub(in crate::adapters::cli) fn graph_query_helpers_help() -> &'static str {
    "codebase-graph query-helpers\n\nUSAGE:\n  codebase-graph query-helpers [--format json|block] [--json] [--pretty]\n\nOPTIONS:\n  --format <format>         block or json; defaults to block\n  --json                    Emit compact JSON output\n  --pretty                  Pretty-print JSON output"
}

pub(in crate::adapters::cli) fn graph_architecture_queries_help() -> &'static str {
    "codebase-graph codebase-architecture-queries\n\nUSAGE:\n  codebase-graph codebase-architecture-queries [--group <name>] [--format json|block] [--json] [--pretty]\n\nOPTIONS:\n  --group <name>            Optional architecture query group to return\n  --format <format>         block or json; defaults to block\n  --json                    Emit compact JSON output\n  --pretty                  Pretty-print JSON output"
}

pub(in crate::adapters::cli) fn graph_search_help() -> &'static str {
    "codebase-graph codebase-search\n\nUSAGE:\n  codebase-graph codebase-search <query> [--repo-root <path>] [--config <path>] [--db <path>] [--manifest <path>] [--limit <n>] [--layer semantic|syntax|hybrid] [--profile <name>] [--detail standard|slim] [--format json|block] [--json]\n\nOPTIONS:\n  <query>                   Search query\n  --limit <n>               Maximum search hits; defaults to 3\n  --layer <layer>           semantic, syntax, or hybrid; defaults to semantic\n  --profile <name>          Context profile label; defaults to brief\n  --budget <n>              Context budget retained in output payload; defaults to 600\n  --context-limit <n>       Context item limit retained for compatibility\n  --detail <level>          standard or slim; defaults to standard\n  --repo-root <path>        Repository root override; auto-detected when omitted\n  --config <path>           Setup config path; defaults to .codebaseGraph/config.json\n  --db <path>               Ladybug database path override\n  --manifest <path>         Manifest path override\n  --format <format>         block or json; defaults to block\n  --json                    Emit compact JSON output"
}

pub(in crate::adapters::cli) fn graph_context_help() -> &'static str {
    "codebase-graph codebase-context\n\nUSAGE:\n  codebase-graph codebase-context [query] [--node-id <id> --node-type <type>] [--repo-root <path>] [--config <path>] [--db <path>] [--manifest <path>] [--limit <n>] [--context-limit <n>] [--layer semantic|syntax|hybrid] [--profile <name>] [--detail standard|slim] [--format json|block] [--json]\n\nOPTIONS:\n  [query]                   Search query used when explicit node lookup is not supplied\n  --node-id <id>            Explicit graph node id\n  --node-type <type>        Explicit graph node type\n  --limit <n>               Maximum search hits in query mode; defaults to 3\n  --context-limit <n>       Maximum explicit context rows; defaults to 3\n  --layer <layer>           semantic, syntax, or hybrid; defaults to semantic\n  --profile <name>          Context profile label; defaults to brief\n  --budget <n>              Context budget retained in output payload; defaults to 600\n  --detail <level>          standard or slim; defaults to standard\n  --repo-root <path>        Repository root override; auto-detected when omitted\n  --config <path>           Setup config path; defaults to .codebaseGraph/config.json\n  --db <path>               Ladybug database path override\n  --manifest <path>         Manifest path override\n  --format <format>         block or json; defaults to block\n  --json                    Emit compact JSON output"
}

pub(in crate::adapters::cli) fn graph_query_help() -> &'static str {
    "codebase-graph graph-query\n\nUSAGE:\n  codebase-graph graph-query <statement> [--repo-root <path>] [--config <path>] [--db <path>] [--manifest <path>] [--limit <rows>] [--parameters <json>] [--json]\n\nOPTIONS:\n  <statement>               Restricted read-only Cypher statement\n  --parameters <json>       JSON object with named query parameters\n  --limit <rows>            Maximum rows to return; defaults to 100 and caps at 1000\n  --repo-root <path>        Repository root override; auto-detected when omitted\n  --config <path>           Setup config path; defaults to .codebaseGraph/config.json\n  --db <path>               Ladybug database path override\n  --manifest <path>         Manifest path override\n  --json                    Emit JSON output"
}
