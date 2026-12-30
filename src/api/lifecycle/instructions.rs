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
- Use `graph_health` to check migration status and source freshness. Inspect available grammars with `graph_schema` and `graph_syntax`. Find names and kinds with `graph_search`.
- Navigate from a returned node ID with `graph_context`. Check field names and child order in the syntax tree. Verify behavior against the source.
- For native Tree-sitter patterns consult `graph_query_helpers`, then use read-only `graph_query` with language and query.
- Repository-local agent hooks may inject bounded `graph_health` and `graph_search` results. Automatic hook context is only orientation. These hook failures fail open and never authorize a write.
- CLI equivalents include `{command} syntax <language>`, `{command} codebase-search <query>`, `{command} codebase-context --node-id <id>` and `{command} graph-query --language rust --query '(function_item) @item'`.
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
