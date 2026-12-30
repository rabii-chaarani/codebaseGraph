//! Operations and response projections shared by the internal collector and external workload.
use super::request;
use super::{
    CodebaseGraphApi, FixtureRoot, NativeSyntaxMaterializationResponse, OperationInvocation,
    OperationRequest, OutputFormat, RepoSelector, RepositoryLifecycleRequest,
};
use serde_json::{json, Value};
pub(super) fn selector(root: &FixtureRoot) -> RepoSelector {
    RepoSelector {
        repo_root: Some(root.path().to_path_buf()),
        ..RepoSelector::default()
    }
}

pub(super) fn execute(request: OperationRequest) -> Result<Value, String> {
    CodebaseGraphApi::new()
        .execute_operation(&request)
        .map(|response| response.payload)
        .map_err(|error| format!("{}: {}", error.code, error.message))
}

/// Install through the public producer; do not synthesize a managed manifest or
/// ownership record. MCP/client and agent-hook installation are explicitly off.
pub fn install(root: &FixtureRoot) -> Result<Value, String> {
    execute(OperationRequest::Setup(RepositoryLifecycleRequest {
        repo: selector(root),
        action: "setup".into(),
        output_format: OutputFormat::Typed,
        dry_run: false,
        mcp_client: Some("none".into()),
        agent_hooks: "none".into(),
        mcp_config_path: None,
        instructions_target: Some("skip".into()),
        skip_mcp_config: true,
        mode: "full".into(),
        include_fts: false,
    }))
}

pub fn materialize(
    root: &FixtureRoot,
    mode: &str,
) -> Result<NativeSyntaxMaterializationResponse, String> {
    let repo = selector(root);
    let payload = execute(OperationRequest::Materialize(request::materialization(
        repo,
        mode,
        false,
        Some(1),
    )))?;
    serde_json::from_value(payload).map_err(|error| format!("materialization response: {error}"))
}

fn read(root: &FixtureRoot, operation: &str, arguments: Value) -> Result<Value, String> {
    CodebaseGraphApi::new()
        .execute_invocation(
            operation,
            &OperationInvocation {
                repo: selector(root),
                arguments,
                output_format: OutputFormat::Typed,
            },
        )
        .map(|response| response.payload)
        .map_err(|error| format!("{}: {}", error.code, error.message))
}
pub fn health(root: &FixtureRoot) -> Result<Value, String> {
    read(root, "health", json!({}))
}
fn nodes(result: Value) -> Result<Vec<Value>, String> {
    if result["truncated"] != false {
        return Err(format!("incomplete syntax response: {result}"));
    }
    result["nodes"]
        .as_array()
        .cloned()
        .ok_or("missing syntax nodes".into())
}
pub(super) fn functions(root: &FixtureRoot, pending_edit: bool) -> Result<Vec<Value>, String> {
    let all = nodes(read(
        root,
        "search",
        json!({"kind":"function_item","limit":1000}),
    )?)?;
    let mut rows = Vec::new();
    for function in all {
        let children = nodes(read(
            root,
            "context",
            json!({"node_id":function["id"],"relation":"children","limit":100}),
        )?)?;
        let name = children
            .iter()
            .find(|node| node["field"] == "name" && node["kind"] == "identifier")
            .ok_or("missing function identifier")?;
        rows.push(json!([name["preview"], function, children]));
    }
    // Native patterns only run on verified source. During interruption the
    // persisted tree remains readable, but the changed file must be withheld.
    let query = read(
        root,
        "query",
        json!({"language":"rust","query":"(function_item name: (identifier) @name)","limit":1000}),
    )?;
    if query["truncated"] != false {
        return Err("function query truncated".into());
    }
    let issues = query["issues"].as_object().ok_or("query issues missing")?;
    if issues.is_empty() == pending_edit
        || query["complete"] != issues.is_empty()
        || (!issues.is_empty() && query["issues"] != json!({"src/lib.rs":"changed"}))
    {
        return Err(format!("unexpected function query issues: {query}"));
    }
    let mut ids = Vec::new();
    for row in &rows {
        let name = row[2]
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n["field"] == "name")
            .unwrap();
        if !issues.contains_key(name["id"]["path"].as_str().ok_or("missing path")?) {
            ids.push(&name["id"]);
        }
    }
    let captures = query["matches"]
        .as_array()
        .ok_or("missing matches")?
        .iter()
        .map(|m| &m["captures"][0]["id"])
        .collect::<Vec<_>>();
    if ids != captures {
        return Err(format!(
            "native query differs from indexed functions: {query}"
        ));
    }
    Ok(rows)
}

#[derive(Debug, PartialEq, Eq)]
pub struct BehaviorSnapshot {
    function_rows: Vec<Value>,
    stable_search: Vec<Value>,
    revision_search: Vec<Value>,
    revision_context: Vec<Value>,
}
impl BehaviorSnapshot {
    pub fn observe(root: &FixtureRoot, revision: usize) -> Result<Self, String> {
        Self::observe_generation(root, revision, false)
    }
    pub(super) fn observe_generation(
        root: &FixtureRoot,
        revision: usize,
        pending_edit: bool,
    ) -> Result<Self, String> {
        let function_rows = functions(root, pending_edit)?;
        let revision_name = format!("revision_{revision}");
        let mut names = function_rows
            .iter()
            .map(|row| row[0].as_str().ok_or("missing function name"))
            .collect::<Result<Vec<_>, _>>()?;
        names.sort_unstable();
        let mut expected = vec![revision_name.as_str(), "stable_helper"];
        expected.sort_unstable();
        if names != expected {
            return Err(format!("unexpected reachable function names: {names:?}"));
        }
        let search = |query: &str| -> Result<Vec<Value>, String> {
            let results = nodes(read(root, "search", json!({"query":query,"limit":100}))?)?;
            if !results.iter().any(|hit| {
                hit["kind"] == "identifier" && hit["preview"] == query && hit["field"] == "name"
            }) {
                return Err(format!("missing function name {query}"));
            }
            project_search(&results)
        };
        let stable_search = search("stable_helper")?;
        let revision_search = search(&revision_name)?;
        let selected = revision_search
            .iter()
            .find(|hit| hit["preview"] == revision_name && hit["field"] == "name")
            .unwrap();
        let context = nodes(read(
            root,
            "context",
            json!({"node_id":selected["id"],"relation":"ancestors","limit":100}),
        )?)?;
        if context
            .first()
            .is_none_or(|node| node["kind"] != "function_item")
        {
            return Err("revision context lacks function".into());
        }
        let revision_context = context
            .iter()
            .map(project_context)
            .collect::<Result<_, _>>()?;
        Ok(Self {
            function_rows,
            stable_search,
            revision_search,
            revision_context,
        })
    }
}

/// Syntax identities are content-addressed and portable across both control
/// arms. Preserve the complete hit and order, including repeated nodes.
pub(super) fn project_search(rows: &[Value]) -> Result<Vec<Value>, String> {
    rows.iter().map(project_context).collect()
}
pub(super) fn project_context(row: &Value) -> Result<Value, String> {
    if !row["id"]["path"].is_string()
        || !row["id"]["tree_key"].is_string()
        || !row["id"]["ordinal"].is_u64()
        || !row["kind"].is_string()
        || !row["language"].is_string()
        || !row["bytes"]["start"].is_u64()
        || !row["bytes"]["end"].is_u64()
        || !row["lines"]["start"].is_u64()
        || !row["lines"]["end"].is_u64()
        || !row["child_count"].is_u64()
        || !row["missing"].is_boolean()
        || !row["error"].is_boolean()
        || !row["has_error"].is_boolean()
        || row
            .get("field")
            .is_none_or(|v| !v.is_null() && !v.is_string())
        || row
            .get("preview")
            .is_none_or(|v| !v.is_null() && !v.is_string())
    {
        return Err(format!("invalid syntax hit: {row}"));
    }
    Ok(row.clone())
}
