use super::*;
pub(super) fn search(request: &mut SearchRequest) {
    request.query = request.query.trim().to_string();
    normalize_layer(&mut request.layer);
    default_string(&mut request.profile, DEFAULT_PROFILE);
    default_string(&mut request.detail, DEFAULT_DETAIL);
}
pub(super) fn context(request: &mut ContextRequest) {
    normalize_layer(&mut request.layer);
    default_string(&mut request.profile, DEFAULT_PROFILE);
    default_string(&mut request.detail, DEFAULT_DETAIL);
    request.query = normalized_optional_string(request.query.take());
    request.node_id = normalized_optional_string(request.node_id.take());
    request.node_type = normalized_optional_string(request.node_type.take());
}
pub(super) fn normalize_layer(layer: &mut String) {
    *layer = layer.trim().to_ascii_lowercase();
    default_string(layer, DEFAULT_LAYER);
}
