use crate::api::lifecycle::state::GraphStatePaths;
use crate::protocol::{NativeSyntaxMaterializationRequest, NativeSyntaxMaterializationResponse};
#[cfg(test)]
use serde_json::json;
#[cfg(test)]
use std::path::Path;

mod report;
pub(super) use report::materialization_payload;
pub(super) fn dry_run_materialization_payload(
    request: &NativeSyntaxMaterializationRequest,
    paths: &GraphStatePaths,
) -> Result<serde_json::Value, String> {
    let plan =
        crate::api::materialization::syntax_plan(request).map_err(|error| error.to_string())?;
    Ok(materialization_payload(&plan, "dry_run", paths))
}

#[cfg(test)]
#[test]
fn setup_reports_ignored_paths() {
    let paths = GraphStatePaths::derive(Path::new("example"));
    let r = NativeSyntaxMaterializationResponse {
        diagnostics: vec!["Ignored file: a".into()],
        ..Default::default()
    };
    let value = report::materialization_payload(&r, "full", &paths);
    assert_eq!(value["ignored_paths"], json!(["a"]));
    assert_eq!(value["manifest_path"], json!(paths.manifest_path));
}
