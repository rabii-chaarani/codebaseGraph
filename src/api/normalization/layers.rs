use super::*;
pub(super) fn validate_graph_layer(layer: &str) -> Result<(), ApiError> {
    if matches!(layer, "semantic" | "syntax" | "hybrid") {
        Ok(())
    } else {
        Err(ApiError::new(
            "invalid_graph_layer",
            "graph layer must be one of semantic, syntax, or hybrid",
        ))
    }
}

pub(super) fn validate_context_layer_target(
    layer: &str,
    node_type: Option<&str>,
) -> Result<(), ApiError> {
    match (layer, node_type) {
        ("semantic", Some("SyntaxCapture")) => Err(ApiError::new(
            "invalid_graph_layer_target",
            "semantic context does not accept SyntaxCapture targets",
        )),
        ("syntax", Some(node_type)) if node_type != "SyntaxCapture" => Err(ApiError::new(
            "invalid_graph_layer_target",
            "syntax context requires a SyntaxCapture target",
        )),
        _ => Ok(()),
    }
}
