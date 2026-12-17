use super::*;
pub(super) fn list_bundles_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "include_structured_content": {"type": "boolean", "default": false}
        },
        "additionalProperties": false
    })
}

pub(super) fn directory_schema() -> Value {
    schema_with_properties(
        json!({"bundle_id": {"type": "string"}, "path": {"type": "string"}}),
        &["bundle_id", "path"],
    )
}

pub(super) fn concept_schema() -> Value {
    schema_with_properties(
        json!({"bundle_id": {"type": "string"}, "concept_id": {"type": "string"}}),
        &["bundle_id", "concept_id"],
    )
}

pub(super) fn search_schema() -> Value {
    schema_with_properties(
        json!({
            "text": {"type": "string"},
            "bundle_id": {"type": ["string", "null"]},
            "concept_type": {"type": ["string", "null"]},
            "tags": {"type": "array", "items": {"type": "string"}, "default": []},
            "limit": {"type": "integer", "minimum": 1, "maximum": 100, "default": 20}
        }),
        &["text"],
    )
}

pub(super) fn neighborhood_schema() -> Value {
    schema_with_properties(
        json!({
            "bundle_id": {"type": "string"},
            "concept_id": {"type": "string"},
            "depth": {"type": "integer", "minimum": 1, "maximum": 3, "default": 1},
            "limit": {"type": "integer", "minimum": 1, "maximum": 100, "default": 20}
        }),
        &["bundle_id", "concept_id"],
    )
}

pub(super) fn diagnostics_schema() -> Value {
    schema_with_properties(
        json!({
            "bundle_id": {"type": "string"},
            "profile": {"enum": ["consume", "conformant", "recommended"]}
        }),
        &["bundle_id", "profile"],
    )
}

pub(super) fn recent_changes_schema() -> Value {
    schema_with_properties(
        json!({
            "bundle_id": {"type": "string"},
            "path": {"type": ["string", "null"]},
            "limit": {"type": "integer", "minimum": 1, "maximum": 500, "default": 50}
        }),
        &["bundle_id"],
    )
}
