use crate::api::catalog::supported_syntax_languages;
use crate::api::normalization::{
    DEFAULT_CONTEXT_LIMIT, DEFAULT_DETAIL, DEFAULT_LAYER, DEFAULT_PROFILE, DEFAULT_QUERY_LIMIT,
    DEFAULT_SEARCH_BUDGET, DEFAULT_SEARCH_LIMIT,
};
use serde_json::json;
pub(super) fn health_request_schema() -> serde_json::Value {
    json!({
        "confirm_legacy_quiescence": {
            "type": "boolean",
            "default": false,
            "description": "Confirm all old daemons/helpers have been stopped and upgraded before this maintenance request. This operator precondition does not replace destination ownership checks."
        }
    })
}

pub(super) fn empty_request_schema() -> serde_json::Value {
    json!({})
}

pub(super) fn search_request_schema() -> serde_json::Value {
    json!({
        "query": {"type": "string"},
        "layer": {"type": "string", "enum": ["semantic", "syntax", "hybrid"], "default": DEFAULT_LAYER},
        "limit": {"type": "integer", "minimum": 1, "default": DEFAULT_SEARCH_LIMIT},
        "profile": {"type": "string", "default": DEFAULT_PROFILE},
        "budget": {"type": "integer", "minimum": 0, "default": DEFAULT_SEARCH_BUDGET},
        "context_limit": {"type": "integer", "minimum": 0, "default": DEFAULT_CONTEXT_LIMIT},
        "max_depth": {"type": "integer", "minimum": 0},
        "detail": {"type": "string", "enum": ["standard", "slim"], "default": DEFAULT_DETAIL},
    })
}

pub(super) fn context_request_schema() -> serde_json::Value {
    let mut schema = search_request_schema();
    schema["node_id"] = json!({"type":"string"});
    schema["node_type"] = json!({"type":"string"});
    schema
}

pub(super) fn impact_request_schema() -> serde_json::Value {
    let mut schema = context_request_schema();
    let properties = schema.as_object_mut().unwrap();
    properties.remove("layer");
    properties.remove("profile");
    schema
}

pub(super) fn query_request_schema() -> serde_json::Value {
    json!({
        "statement": {"type": "string"},
        "parameters": {"type": "object"},
        "query": {"type": "string"},
        "limit": {"type": "integer", "minimum": 1, "maximum": 1000, "default": DEFAULT_QUERY_LIMIT},
    })
}

pub(super) fn architecture_queries_request_schema() -> serde_json::Value {
    json!({
        "group": {"type": "string"},
    })
}

pub(super) fn syntax_request_schema() -> serde_json::Value {
    json!({
        "language": {"type": "string", "enum": supported_syntax_languages()},
    })
}

#[test]
fn context_extends_search_with_node_selectors() {
    let mut context = context_request_schema();
    for key in ["node_id", "node_type"] {
        assert_eq!(
            context.as_object_mut().unwrap().remove(key),
            Some(json!({"type":"string"}))
        );
    }
    assert_eq!(context, search_request_schema());
}
