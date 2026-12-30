use super::*;
use crate::{parser::grammar_node_types, profiles::built_in_profiles, protocol::LanguageProfile};
use sha2::{Digest, Sha256};

fn profiles() -> impl Iterator<Item = LanguageProfile> {
    built_in_profiles()
        .into_iter()
        .filter(|p| grammar_node_types(p).is_some())
}
fn profile(language: &str) -> Result<LanguageProfile> {
    profiles()
        .find(|p| p.language == language)
        .ok_or_else(|| invalid("unsupported syntax language"))
}
/// Identity shared by the syntax writer and native query consumer.
pub fn syntax_fingerprint(language: &str) -> Result<[u8; 32]> {
    let p = profile(language)?;
    let mut h = Sha256::new();
    for part in [
        "syntax-v6/default",
        language,
        &p.grammar_version,
        grammar_node_types(&p).unwrap(),
    ] {
        h.update((part.len() as u64).to_le_bytes());
        h.update(part);
    }
    Ok(h.finalize().into())
}
fn languages() -> Vec<String> {
    profiles().map(|p| p.language).collect()
}
pub(super) fn catalog(id: &str, args: &Value) -> Result<Value> {
    match id {
        "schema" => Ok(
            json!({"languages":languages(),"node_id":["path","tree_key","ordinal"],"lines":"one-based","bytes":"zero-based, exclusive end"}),
        ),
        "query-helpers" => Ok(
            json!({"language":"rust","query":"(function_item name: (identifier) @name)","max_query_bytes":4096}),
        ),
        _ => {
            let p = profile(string(args, "language")?)?;
            let nodes: Value =
                serde_json::from_str(grammar_node_types(&p).unwrap()).map_err(invalid)?;
            Ok(json!({"language":p.language,"nodes":nodes}))
        }
    }
}
fn descriptor(
    id: &'static str,
    name: &'static str,
    summary: &'static str,
    request_schema: fn() -> Value,
) -> OperationDescriptor {
    OperationDescriptor {
        id,
        summary,
        request_schema,
        surfaces: &["api", "cli", "mcp"],
        supported_outputs: &[OutputFormat::Typed, OutputFormat::Block],
        mcp_tool_name: Some(name),
    }
}
pub(crate) fn descriptors() -> impl Iterator<Item = OperationDescriptor> {
    metadata().into_iter().chain(reads())
}
fn metadata() -> [OperationDescriptor; 4] {
    [
        descriptor(
            "health",
            "graph_health",
            "Inspect syntax generation, diagnostics and source freshness",
            || json!({}),
        ),
        descriptor(
            "schema",
            "graph_schema",
            "List available grammars and syntax identity fields",
            || json!({}),
        ),
        descriptor(
            "query-helpers",
            "graph_query_helpers",
            "Show a native Tree-sitter pattern",
            || json!({}),
        ),
        descriptor(
            "syntax",
            "graph_syntax",
            "List native grammar node types",
            || json!({"language":language()}),
        ),
    ]
}
fn reads() -> [OperationDescriptor; 3] {
    [
        descriptor(
            "search",
            "graph_search",
            "Find indexed syntax by keyword or exact filters",
            || json!({"query":text(),"kind":text(),"label":text(),"path":text(),"limit":limit()}),
        ),
        descriptor(
            "context",
            "graph_context",
            "Navigate a node_id or locate the node enclosing a path and byte",
            context,
        ),
        descriptor(
            "query",
            "graph_query",
            "Run a native Tree-sitter pattern on verified source",
            || json!({"language":language(),"query":text(),"path":text(),"limit":limit()}),
        ),
    ]
}
fn text() -> Value {
    json!({"type":"string","minLength":1})
}
fn language() -> Value {
    json!({"type":"string","enum":languages()})
}
fn limit() -> Value {
    json!({"type":"integer","minimum":1,"maximum":1000})
}
fn context() -> Value {
    let index = json!({"type":"integer","minimum":0});
    json!({"path":text(),"byte":index,"limit":limit(),
    "node_id":{"type":"object","required":["path","tree_key","ordinal"],"additionalProperties":false,"properties":{"path":text(),"tree_key":text(),"ordinal":index}},
    "relation":{"type":"string","enum":["current","parent","ancestors","children","siblings"]}})
}
