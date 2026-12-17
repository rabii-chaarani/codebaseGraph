use super::*;
pub(in crate::api::lifecycle) fn materialization_payload(
    response: &NativeSyntaxMaterializationResponse,
    mode: &str,
    paths: &GraphStatePaths,
) -> serde_json::Value {
    crate::api::materialization::plan_materialization_payload(response, mode, &paths.manifest_path)
}
