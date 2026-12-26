use super::*;
pub(super) fn describe(
    request: &LadybugWritePhaseRequest,
    object: &mut serde_json::Map<String, serde_json::Value>,
) {
    let staged = match &request.phase {
        LadybugWritePhase::Copy { statement, .. } => copy_source_metadata(statement),
        _ => None,
    };
    object.insert(
        "staged_file_path".into(),
        serde_json::json!(staged.as_ref().map(|(path, _)| path)),
    );
    object.insert(
        "staged_file_bytes".into(),
        serde_json::json!(staged.as_ref().map(|(_, bytes)| bytes)),
    );
}
