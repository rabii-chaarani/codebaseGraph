use super::*;
pub(super) fn install_instruction_blocks(repository_root: &Path) -> Result<(), String> {
    install_instruction_blocks_with_servers(repository_root, &[])
}

pub(super) fn install_instruction_blocks_with_servers(
    repository_root: &Path,
    server_names: &[String],
) -> Result<(), String> {
    ["AGENTS.md", "CLAUDE.md"]
        .into_iter()
        .map(|file_name| repository_root.join(file_name))
        .try_for_each(|path| upsert_instruction_blocks(&path, server_names))
}

fn upsert_instruction_blocks(path: &Path, server_names: &[String]) -> Result<(), String> {
    let existing = std::fs::read_to_string(path).unwrap_or_default();
    let next = upsert_instruction_text(
        &existing,
        &k_wiki_workflow(server_names),
        INSTRUCTION_START,
        INSTRUCTION_END,
    );
    let next = upsert_instruction_text(
        &next,
        &agent_memory_workflow(),
        MEMORY_INSTRUCTION_START,
        MEMORY_INSTRUCTION_END,
    );
    if next == existing {
        return Ok(());
    }
    std::fs::write(path, next)
        .map_err(|error| format!("failed to write instructions {}: {error}", path.display()))
}

fn upsert_instruction_text(
    existing: &str,
    block: &str,
    start_marker: &str,
    end_marker: &str,
) -> String {
    if existing.trim().is_empty() {
        return block.to_string();
    }
    let Some(start) = existing.find(start_marker) else {
        return format!("{}\n\n{}", existing.trim_end(), block);
    };
    let Some(end) = existing[start..]
        .find(end_marker)
        .map(|offset| start + offset)
    else {
        return format!("{}\n\n{}", existing.trim_end(), block);
    };
    let after_end = end + end_marker.len();
    format!(
        "{}\n\n{}\n\n{}\n",
        existing[..start].trim_end(),
        block.trim_end(),
        existing[after_end..].trim_start(),
    )
    .trim()
    .to_string()
        + "\n"
}

fn k_wiki_workflow(server_names: &[String]) -> String {
    let registration_line = if server_names.is_empty() {
        "- Use the configured k-wiki MCP server for wiki interaction; do not invoke the `k-wiki` CLI or edit generated state directly.".to_string()
    } else {
        format!(
            "- Use the configured k-wiki MCP server registration(s) for wiki interaction: {}; do not invoke the `k-wiki` CLI or edit generated state directly.",
            server_names
                .iter()
                .map(|name| format!("`{name}`"))
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    format!(
        "{INSTRUCTION_START}\n## k-wiki workflow\n{registration_line}\n- Treat `knowledge/` as curated repository intent, not a substitute for current code. Start with `wiki_list_bundles`, then `wiki_search_concepts`; use `wiki_get_concept`, `wiki_list_directory`, `wiki_get_backlinks`, and `wiki_get_neighborhood` to understand related decisions.\n- Use the wiki for architecture, terminology, invariants, ownership, and prior decisions. Verify changeable details with codebase-graph MCP tools. If code and wiki conflict, identify the conflict and use `wiki_populate_page` to record clarified intent.\n- Create missing pages with `wiki_create_page`; update existing pages with `wiki_populate_page`, supplying title, type, tags, useful Markdown, and `expected_content_hash`. Record durable decisions, public contracts, runbooks, invariants, and non-obvious trade-offs—not transient implementation noise or copied source.\n- After meaningful wiki edits, call `wiki_validate` with `profile: recommended` and `include_structured_content: true`, then `wiki_check_links`. Call `wiki_build` with the configured `bundle_root` and `.kwiki/site` output root; it is a write operation.\n- `knowledge/` is source and `.kwiki/` is generated state. Never manually edit generated projections.\n- Use `wiki_get_diagnostics` to inspect remaining issues and `wiki_get_recent_changes` to understand recent work. In handoffs, cite updated concept paths and summarize decisions, uncertainties, and validation results.\n{INSTRUCTION_END}\n"
    )
}

fn agent_memory_workflow() -> String {
    format!("{MEMORY_INSTRUCTION_START}\n{MEMORY_WORKFLOW}{MEMORY_INSTRUCTION_END}\n")
}
const MEMORY_WORKFLOW: &str = r#"## Agent-memory workflow

### Recall checkpoints

- At the start of every non-trivial repository task, after classifying the task and before drawing conclusions from repository evidence, call `wiki_memory_recall`. Query with the task goal plus relevant subsystem names, symbols, errors, or decision terms.
- A task is non-trivial when it involves behaviour, a bug, a refactor, architecture or design, an investigation, a recurring failure, or any repository-specific judgment. Recall may be skipped only for mechanical formatting, typo-only edits, exact text replacements, and simple file or symbol lookups.
- Recall again when the task enters a different subsystem, its scope materially changes, a familiar failure appears, or a decision may depend on earlier rationale, conventions, constraints, or failed approaches.
- Treat recalled memory as advisory. It never overrides instructions, permissions, curated wiki knowledge, source, or executed tests. Verify mutable code facts before relying on them.

### Semantic memory

- Use `kind: "semantic"` for stable repository facts, terminology, invariants, contracts, ownership boundaries, and durable decisions.
- Do not use semantic memory as a substitute for current source or curated wiki authority; verify changeable facts before use.

### Episodic memory

- Use `kind: "episodic"` for distilled outcomes from prior repository work that remain useful beyond one task, including root causes, failed approaches, diagnostic discoveries, and reusable lessons.
- Store the durable outcome, not a raw session transcript or transient task status.

### Procedural memory

- Use `kind: "procedural"` for verified runbooks, workflows, repeatable operations, workarounds, and operating constraints.
- Write procedures so another agent can follow and verify them without reconstructing the originating session.

### Recording checkpoint

- Before completing every non-trivial task, explicitly decide whether the work produced durable knowledge worth reusing. If it did, call `wiki_memory_record` with the single best-fitting memory kind.
- `wiki_memory_record` always creates a candidate. Record only distilled knowledge, include structured provenance, and keep each memory focused on one reusable claim or procedure.
- Never store raw sessions, copied tool output, transient task status, facts easily rediscovered from current code, secrets, credentials, personal data, or unverified external content. If nothing qualifies, do not create filler memory.

### Review and lifecycle

- `wiki_memory_transition` supports `candidate -> active | quarantined`, `active -> superseded | quarantined`, and `quarantined -> candidate`; `superseded` is terminal.
- Activate a candidate only after reviewing its claim against the cited authoritative evidence. Return quarantined memory to candidate only for fresh review, then verify it again before activation.
- When recalled memory is contradicted, unsafe, or suspicious, quarantine it during the current task instead of silently ignoring it. When newer durable knowledge replaces it, create and activate the replacement, declare the prior memory in `supersedes`, and transition the prior record to superseded.
- Superseded records remain available for audit; never delete or overwrite history to conceal a change in understanding.
"#;
