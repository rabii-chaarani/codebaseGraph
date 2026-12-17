use super::*;
pub(super) fn empty_schema() -> Value {
    json!({"type": "object", "properties": {}, "additionalProperties": false})
}

pub(super) fn validate_bundle_schema() -> Value {
    schema_with_properties(
        json!({
            "bundle_root": {"type": "string"},
            "profile": {"enum": ["consume", "conformant", "recommended"]}
        }),
        &["bundle_root", "profile"],
    )
}

pub(super) fn check_links_schema() -> Value {
    schema_with_properties(
        json!({
            "bundle_root": {"type": "string"}
        }),
        &["bundle_root"],
    )
}

pub(super) fn build_projection_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "bundle_roots": {"type": "array", "items": {"type": "string"}},
            "generated_at": {"type": "string"},
            "source_revision": {"type": ["string", "null"]}
        },
        "required": ["bundle_roots", "generated_at"],
        "additionalProperties": false
    })
}

pub(super) fn create_bundle_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "bundle_id": {"type": "string"},
            "repository_id": {"type": "string"},
            "bundle_path": {"type": "string"},
            "okf_version": {"type": "string"},
            "title": {"type": ["string", "null"]},
            "body_markdown": {"type": ["string", "null"]},
            "include_structured_content": {"type": "boolean", "default": false}
        },
        "required": ["bundle_id", "repository_id", "bundle_path", "okf_version"],
        "additionalProperties": false
    })
}

pub(super) fn create_page_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "bundle_id": {"type": "string"},
            "page_path": {"type": "string"},
            "type": {"type": "string"},
            "title": {"type": ["string", "null"]},
            "description": {"type": ["string", "null"]},
            "resource": {"type": ["string", "null"]},
            "tags": {"type": "array", "items": {"type": "string"}, "default": []},
            "timestamp": {"type": ["string", "null"]},
            "extensions": {"type": "object", "default": {}},
            "body_markdown": {"type": ["string", "null"]},
            "include_structured_content": {"type": "boolean", "default": false}
        },
        "required": ["bundle_id", "page_path", "type"],
        "additionalProperties": false
    })
}

pub(super) fn populate_page_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "bundle_id": {"type": "string"},
            "page_path": {"type": "string"},
            "frontmatter": {
                "type": "object",
                "properties": {
                    "type": {"type": "string"},
                    "title": {"type": ["string", "null"]},
                    "description": {"type": ["string", "null"]},
                    "resource": {"type": ["string", "null"]},
                    "tags": {"type": "array", "items": {"type": "string"}, "default": []},
                    "timestamp": {"type": ["string", "null"]},
                    "extensions": {"type": "object", "default": {}}
                },
                "required": ["type"],
                "additionalProperties": false
            },
            "body_markdown": {"type": "string"},
            "expected_content_hash": {"type": ["string", "null"]},
            "include_structured_content": {"type": "boolean", "default": false}
        },
        "required": ["bundle_id", "page_path", "frontmatter", "body_markdown"],
        "additionalProperties": false
    })
}

pub(super) fn render_site_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "bundle_ids": {"type": "array", "items": {"type": "string"}},
            "output_root": {"type": "string"},
            "base_url": {"type": "string", "default": ""}
        },
        "required": ["bundle_ids", "output_root"],
        "additionalProperties": false
    })
}

pub(super) fn build_site_schema() -> Value {
    schema_with_properties(
        json!({
            "bundle_root": {"type": "string"},
            "output_root": {"type": "string"},
            "base_url": {"type": "string", "default": ""}
        }),
        &["bundle_root", "output_root"],
    )
}
