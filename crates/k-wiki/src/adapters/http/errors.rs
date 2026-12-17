use super::super::TransportError;
use super::redaction::redact_absolute_paths;
use axum::{http::StatusCode, Json};
use serde_json::{json, Value};
pub fn safe_error_response(error: &TransportError) -> (StatusCode, Json<Value>) {
    (
        status_for_error_code(&error.code),
        Json(json!({
            "error": {
                "code": error.code,
                "message": redact_absolute_paths(&error.message),
                "details": error.details.as_ref().map(sanitize_json_value),
                "retryable": error.retryable,
            }
        })),
    )
}

pub fn status_for_error_code(code: &str) -> StatusCode {
    match code {
        "invalid_request" | "invalid_frontmatter" => StatusCode::BAD_REQUEST,
        "bundle_not_found" | "concept_not_found" => StatusCode::NOT_FOUND,
        "bundle_exists" | "concept_exists" | "write_conflict" | "build_in_progress" => {
            StatusCode::CONFLICT
        }
        "projection_unavailable" | "graph_context_unavailable" | "source_unavailable" => {
            StatusCode::SERVICE_UNAVAILABLE
        }
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
}
fn sanitize_json_value(value: &Value) -> Value {
    match value {
        Value::Array(items) => Value::Array(items.iter().map(sanitize_json_value).collect()),
        Value::Object(entries) => Value::Object(
            entries
                .iter()
                .map(|(key, value)| (key.clone(), sanitize_json_value(value)))
                .collect(),
        ),
        Value::String(text) => Value::String(redact_absolute_paths(text)),
        _ => value.clone(),
    }
}
