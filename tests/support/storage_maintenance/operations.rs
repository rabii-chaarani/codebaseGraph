//! Operations and response projections shared by the internal collector and external workload.
use super::{
    CodebaseGraphApi, ContextRequest, FixtureRoot, HealthRequest, MaterializationRequest,
    NativeSyntaxMaterializationResponse, OperationRequest, OutputFormat, QueryRequest,
    RepoSelector, RepositoryLifecycleRequest, SearchRequest,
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
        include_fts: true,
    }))
}

pub fn materialize(
    root: &FixtureRoot,
    mode: &str,
) -> Result<NativeSyntaxMaterializationResponse, String> {
    materialize_selected(selector(root), mode)
}

pub(super) fn materialize_selected(
    repo: RepoSelector,
    mode: &str,
) -> Result<NativeSyntaxMaterializationResponse, String> {
    let payload = execute(OperationRequest::Materialize(MaterializationRequest {
        repo,
        native_request_path: None,
        source_root: None,
        mode: mode.into(),
        include_fts: true,
        use_git: false,
        git_diff: false,
        git_base: None,
        include_patterns: Vec::new(),
        exclude_patterns: Vec::new(),
        candidate_paths: Vec::new(),
        parallel: false,
        spill_chunk_mib: None,
        max_parallelism: Some(1),
        progress: false,
        output_format: OutputFormat::Typed,
    }))?;
    serde_json::from_value(payload).map_err(|error| format!("materialization response: {error}"))
}

pub fn health(root: &FixtureRoot) -> Result<Value, String> {
    execute(OperationRequest::Health(HealthRequest {
        repo: selector(root),
        confirm_legacy_quiescence: false,
        refresh_status: None,
        output_format: OutputFormat::Typed,
    }))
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
        let query = execute(OperationRequest::Query(QueryRequest {
            repo: selector(root),
            statement: "MATCH (n:Function) RETURN n.label, n.path, n.line_start, n.line_end, n.summary ORDER BY n.path, n.line_start, n.label".into(),
            parameters: json!({}), limit: 100, output_format: OutputFormat::Typed,
        }))?;
        if query["truncated"] != false {
            return Err("function query is truncated or lacks completeness".into());
        }
        let function_rows = query["rows"]
            .as_array()
            .ok_or("missing function rows")?
            .clone();
        let revision_name = format!("revision_{revision}");
        let mut names = Vec::new();
        for row in &function_rows {
            let row = row.as_array().ok_or("function row is not an array")?;
            if row.len() != 5 {
                return Err("function projection columns changed".into());
            }
            names.push(row[0].as_str().ok_or("function name is not a string")?);
        }
        names.sort_unstable();
        let mut expected = vec![revision_name.as_str(), "stable_helper"];
        expected.sort_unstable();
        if names != expected {
            return Err(format!("unexpected reachable function names: {names:?}"));
        }
        let stable = search(root, "stable_helper")?;
        let current = search(root, &revision_name)?;
        let selected = current
            .iter()
            .find(|hit| hit["label"] == revision_name && hit["type"] == "Function")
            .ok_or("search did not find current revision function")?;
        if !stable
            .iter()
            .any(|hit| hit["label"] == "stable_helper" && hit["type"] == "Function")
        {
            return Err("search did not find unchanged helper".into());
        }
        let context = execute(OperationRequest::Context(ContextRequest {
            repo: selector(root),
            query: None,
            layer: "semantic".into(),
            profile: "definitions".into(),
            limit: 100,
            budget: 10000,
            context_limit: 100,
            max_depth: Some(1),
            detail: "slim".into(),
            node_id: Some(
                selected["id"]
                    .as_str()
                    .ok_or("search result has no node identity")?
                    .into(),
            ),
            node_type: Some("Function".into()),
            output_format: OutputFormat::Typed,
        }))?;
        let context = context["context"]
            .as_array()
            .ok_or("missing explicit-node context")?;
        if context.is_empty() {
            return Err("definitions context is unexpectedly empty".into());
        }
        let mut revision_context = context
            .iter()
            .map(project_context)
            .collect::<Result<Vec<_>, _>>()?;
        revision_context.sort_by_key(Value::to_string);
        Ok(Self {
            function_rows,
            stable_search: project_search(&stable)?,
            revision_search: project_search(&current)?,
            revision_context,
        })
    }
}

fn search(root: &FixtureRoot, query: &str) -> Result<Vec<Value>, String> {
    let result = execute(OperationRequest::Search(SearchRequest {
        repo: selector(root),
        query: query.into(),
        layer: "semantic".into(),
        profile: "definitions".into(),
        limit: 100,
        budget: 10000,
        context_limit: 2,
        max_depth: Some(1),
        detail: "slim".into(),
        output_format: OutputFormat::Typed,
    }))?;
    result["results"]
        .as_array()
        .cloned()
        .ok_or("missing search results".into())
}

/// Omit only repository-specific node IDs/evidence chains. Preserve ranked
/// order, scores, paths, source spans and content; context keeps multiplicity.
pub(super) fn project_search(rows: &[Value]) -> Result<Vec<Value>, String> {
    rows.iter()
        .map(|row| {
            project(
                row,
                &["type", "label", "layer", "path", "rank_score"],
                &["span", "summary"],
            )
        })
        .collect()
}

pub(super) fn project_context(row: &Value) -> Result<Value, String> {
    project(
        row,
        &["type", "label", "layer", "path", "direction", "relation"],
        &["span", "summary"],
    )
}

fn project(row: &Value, required: &[&str], optional: &[&str]) -> Result<Value, String> {
    let source = row.as_object().ok_or("response row is not an object")?;
    let mut projected = serde_json::Map::new();
    for key in required {
        let value = source
            .get(*key)
            .filter(|value| !value.is_null())
            .ok_or_else(|| format!("response row lacks {key}"))?;
        if (*key == "rank_score" && !value.is_number())
            || (*key != "rank_score" && !value.is_string())
        {
            return Err(format!("response row has invalid {key} type"));
        }
        projected.insert((*key).into(), value.clone());
    }
    for key in optional {
        if let Some(value) = source.get(*key) {
            if (*key == "summary" && !value.is_string()) || (*key == "span" && !value.is_object()) {
                return Err(format!("response row has invalid {key} type"));
            }
            projected.insert((*key).into(), value.clone());
        }
    }
    Ok(Value::Object(projected))
}
