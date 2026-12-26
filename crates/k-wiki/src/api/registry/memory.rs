use super::*;
pub(super) fn record_memory_schema() -> Value {
    schema_with_properties(
        json!({
            "bundle_id": {"type": "string"},
            "memory_id": {"type": "string", "pattern": "^[A-Za-z0-9_-]+$"},
            "kind": {"enum": ["semantic", "episodic", "procedural"]},
            "title": {"type": "string"},
            "description": {"type": ["string", "null"]},
            "body_markdown": {"type": "string"},
            "owner": {"type": "string"},
            "created_at": {"type": "string"},
            "sources": source_schema(),
            "tags": {"type": "array", "items": {"type": "string"}, "default": []},
            "review_after": {"type": ["string", "null"]},
            "supersedes": {"type": "array", "items": {"type": "string"}, "default": []}
        }),
        &[
            "bundle_id",
            "memory_id",
            "kind",
            "title",
            "body_markdown",
            "owner",
            "created_at",
            "sources",
        ],
    )
}

pub(super) fn source_schema() -> Value {
    json!({
        "type": "array",
        "minItems": 1,
        "items": {
            "type": "object",
            "properties": {
                "kind": {"type": "string"},
                "reference": {"type": "string"},
                "content_hash": {"type": ["string", "null"]}
            },
            "required": ["kind", "reference"],
            "additionalProperties": false
        }
    })
}
pub(super) fn recall_memory_schema() -> Value {
    schema_with_properties(
        json!({
            "bundle_id": {"type": "string"},
            "text": {"type": "string"},
            "kinds": {
                "type": "array",
                "items": {"enum": ["semantic", "episodic", "procedural"]},
                "default": []
            },
            "limit": {"type": "integer", "minimum": 1, "maximum": 20, "default": 20}
        }),
        &["bundle_id", "text"],
    )
}

pub(super) fn transition_memory_schema() -> Value {
    schema_with_properties(
        json!({
            "bundle_id": {"type": "string"},
            "memory_id": {"type": "string", "pattern": "^[A-Za-z0-9_-]+$"},
            "to_status": {"enum": ["candidate", "active", "superseded", "quarantined"]},
            "actor": {"type": "string"},
            "transitioned_at": {"type": "string"},
            "reason": {"type": "string"},
            "replacement_id": {"type": ["string", "null"]}
        }),
        &[
            "bundle_id",
            "memory_id",
            "to_status",
            "actor",
            "transitioned_at",
            "reason",
        ],
    )
}
