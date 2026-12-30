use super::*;

pub(super) fn encode(request: &LadybugWritePhaseRequest) -> Result<serde_json::Value, String> {
    let mut trace = serde_json::to_value(request)
        .map_err(|error| format!("failed to encode test phase request: {error}"))?;
    let object = trace
        .as_object_mut()
        .ok_or_else(|| "test phase request did not encode as an object".to_string())?;

    describe(&request.phase, object);
    staged::describe(request, object);
    object.insert("pid".into(), serde_json::json!(std::process::id()));
    object.insert(
        "process_instance".into(),
        serde_json::json!(test_process_instance()?),
    );
    object.insert("success".into(), serde_json::json!(true));
    Ok(trace)
}
fn describe(input: &LadybugWritePhase, object: &mut serde_json::Map<String, serde_json::Value>) {
    let (phase, copy_index, copy_total, target) = match input {
        LadybugWritePhase::Schema { .. } => ("schema", None, None, None),
        LadybugWritePhase::Copy {
            index,
            total,
            statement,
            ..
        } => (
            "copy",
            Some(*index),
            Some(*total),
            Some(copy_target(statement).to_string()),
        ),
        LadybugWritePhase::Index { table } | LadybugWritePhase::ArtIndex { table } => {
            ("index", None, None, Some(table.clone()))
        }
        LadybugWritePhase::PostCopy { .. } => ("postcopy", None, None, None),
    };
    object.insert("phase_kind".into(), serde_json::json!(phase));
    object.insert("copy_index".into(), serde_json::json!(copy_index));
    object.insert("copy_total".into(), serde_json::json!(copy_total));
    object.insert("target".into(), serde_json::json!(target));
}
