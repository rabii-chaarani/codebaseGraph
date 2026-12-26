use super::{tables::TABLE_NAMES, COLUMN_TABLES, NODE_TABLES};
use crate::storage::maintenance::legacy::association::LegacyIssue;

const NODE_FIELDS: [(&[u8], u8, u8); 17] = [
    (b"id", 50, 20),
    (b"label", 50, 20),
    (b"kind", 50, 20),
    (b"language", 50, 20),
    (b"grammar_version", 50, 20),
    (b"path", 50, 20),
    (b"qualified_name", 50, 20),
    (b"scope_id", 50, 20),
    (b"line_start", 23, 2),
    (b"line_end", 23, 2),
    (b"byte_start", 23, 2),
    (b"byte_end", 23, 2),
    (b"tree_sitter_node_type", 50, 20),
    (b"capture_name", 50, 20),
    (b"summary", 50, 20),
    (b"text", 50, 20),
    (b"metadata", 60, 21),
];
const EDGE_FIELDS: [(&[u8], u8, u8); 10] = [
    (b"id", 50, 20),
    (b"kind", 50, 20),
    (b"source_id", 50, 20),
    (b"target_id", 50, 20),
    (b"confidence", 32, 11),
    (b"field_name", 50, 20),
    (b"child_index", 23, 2),
    (b"line_start", 23, 2),
    (b"line_end", 23, 2),
    (b"metadata", 60, 21),
];

pub(in super::super) fn property(
    index: usize,
    property: usize,
) -> Result<(&'static [u8], u8, u8), LegacyIssue> {
    if index < COLUMN_TABLES {
        if let Some(field) = NODE_FIELDS.get(property) {
            return Ok(*field);
        }
        if TABLE_NAMES[index] == "File" && property == 17 {
            return Ok((b"content_hash", 50, 20));
        }
        return Err(LegacyIssue::Unknown);
    }
    if index < NODE_TABLES {
        return EDGE_FIELDS
            .get(property)
            .copied()
            .ok_or(LegacyIssue::Unknown);
    }
    match property {
        0 => Ok((b"_ID", 42, 14)),
        1 => Ok((b"role", 50, 20)),
        _ => Err(LegacyIssue::Unknown),
    }
}
