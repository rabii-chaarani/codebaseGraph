use super::{Field::*, NumberKind::I64, Property, Schema};

pub(super) const SCHEMA: Schema = Schema {
    required: ((1 << 18) - 1) & !(1 << 4) & !(1 << 17),
    fields: &[
        Property(b"id", Text(Some(0))),
        Property(b"label", Text(Some(1))),
        Property(b"kind", Text(Some(2))),
        Property(b"language", Text(None)),
        Property(b"grammar_version", Text(None)),
        Property(b"path", Text(Some(3))),
        Property(b"qualified_name", Text(None)),
        Property(b"scope_id", Text(None)),
        Property(b"line_start", Number(I64, true)),
        Property(b"line_end", Number(I64, true)),
        Property(b"byte_start", Number(I64, true)),
        Property(b"byte_end", Number(I64, true)),
        Property(b"tree_sitter_node_type", Text(None)),
        Property(b"capture_name", Text(None)),
        Property(b"summary", Text(None)),
        Property(b"text", Text(None)),
        Property(b"metadata", Metadata),
        Property(b"content_hash", Text(Some(7))),
    ],
};
