use super::config::server_command;
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};

mod edit;
mod remove;
mod target;
mod write;
pub(super) use edit::upsert_instruction_text;
pub(super) use remove::uninstall_instruction_blocks;
pub(super) use target::instruction_target_path;
pub(super) use write::upsert_instruction_block;
pub(super) fn instruction_block(config_path: &Path) -> String {
    format!(
        "<!-- codebaseGraph:start -->\n\
## codebaseGraph workflow\n\
- Treat the repo-local `.codebaseGraph` graph as the project operating source of truth. It is prohibited to read the code source before you find the target files using the graph.\n\
- Prefer the `codebase_graph` MCP server tools over shell commands whenever they are exposed in the current agent session.\n\
- AI agents receive block output by default for graph CLI and MCP tools; request `output_format: \"json\"` or `include_structured_content: true` only for tests, APIs, or explicit structured-payload debugging.\n\
- Use MCP `graph_search` with `layer: \"semantic\"`, `detail: \"slim\"`, and `context_limit: 1` before answering entity, relationship, or repository-structure questions and before coding tasks.\n\
- Repository-local agent hooks may inject bounded `graph_health` and semantic `graph_search` results for each non-empty prompt. Treat this context as advisory; hook failures fail open after a short deadline and never authorize, deny, or rebuild anything.\n\
- Automatic hook context is only orientation. Before edits or architectural conclusions, call `graph_change_impact` for likely impact or `graph_context` explicitly with `change_impact`, `dependencies`, `callgraph`, or `runtime` as appropriate.\n\
- Use MCP `graph_context` with `layer: \"semantic\"`, `profile: \"<profile>\"`, `detail: \"slim\"`, and `context_limit: 2` when semantic relationships or nearby evidence matter; useful profiles include `definitions`, `dependencies`, `callgraph`, `docs`, `runtime`, and `change_impact`.\n\
- For parse-tree, grammar-field, source-construct, or Tree-sitter node questions, first use MCP `graph_syntax` with the file language, then use `graph_search` with `layer: \"syntax\"` to find `SyntaxCapture` nodes.\n\
- Use MCP `graph_context` with `layer: \"syntax\"` only for a `SyntaxCapture` result, passing its `node_id` and `node_type: \"SyntaxCapture\"`; follow ordered `SyntaxChild` rows through `field_name` and `child_index`.\n\
- Use `layer: \"hybrid\"` only when semantic relationships and syntax structure are both needed; hybrid search returns semantic matches before syntax matches.\n\
- For architecture orientation, use MCP `graph_architecture_queries`, then execute selected read-only statements with MCP `graph_query`.\n\
- Use MCP `graph_schema` or `graph_query_helpers` before writing raw graph queries, and keep `graph_query` read-only.\n\
- If MCP tools are unavailable, fall back to CLI: `{command} codebase-search <query> --layer semantic --no-refresh --detail slim --context-limit 1`, `{command} codebase-context <query> --layer semantic --profile <profile> --no-refresh --detail slim --context-limit 2`, `{command} syntax <language>`, `{command} codebase-search <query> --layer syntax --no-refresh --detail slim --context-limit 1`, `{command} codebase-context --node-id <id> --node-type SyntaxCapture --layer syntax --no-refresh --detail slim --context-limit 2`, `{command} codebase-context <query> --layer hybrid --profile <profile> --no-refresh --detail slim --context-limit 2`, `{command} codebase-architecture-queries`, `{command} graph-query \"<statement>\"`, `{command} schema`, and `{command} query-helpers`.\n\
- Do not rerun install to refresh the graph. The MCP server started from this setup config watches the repo and refreshes automatically; use `{command} build --mode full` only for explicit manual rebuilds. Setup config: `{config_path}`.\n\
<!-- codebaseGraph:end -->\n",
        command = server_command(),
        config_path = config_path.to_string_lossy(),
    )
}

#[cfg(test)]
#[test]
fn inverted_markers_append_safely() {
    let raw = "<!-- codebaseGraph:end -->\n<!-- codebaseGraph:start -->";
    assert_eq!(
        edit::upsert_instruction_text(raw, "block", false),
        (format!("{raw}\n\nblock"), "updated")
    );
}
