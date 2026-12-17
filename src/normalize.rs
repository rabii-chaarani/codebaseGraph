mod context;
mod fields;

use crate::protocol::CaptureMapping;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub(crate) struct SyntaxNode {
    pub(crate) node_type: String,
    pub(crate) text: String,
    pub(crate) line_start: Option<i64>,
    pub(crate) line_end: Option<i64>,
    pub(crate) byte_start: Option<i64>,
    pub(crate) byte_end: Option<i64>,
    pub(crate) capture_name: String,
    pub(crate) field_name: Option<String>,
    pub(crate) children: Vec<SyntaxNode>,
    pub(crate) fields: BTreeMap<String, Value>,
}

pub(crate) fn mapping_for_syntax_node<'a>(
    node: &SyntaxNode,
    mappings: &'a [CaptureMapping],
    ancestors: &[String],
) -> Option<&'a CaptureMapping> {
    let mut fallback = None;
    for mapping in mappings {
        if !mapping.parser_node_types.contains(&node.node_type) {
            continue;
        }
        if mapping.context_rule.is_empty() {
            fallback.get_or_insert(mapping);
        } else if context::matches(&mapping.context_rule, node, ancestors) {
            return Some(mapping);
        }
    }
    fallback
}

#[cfg(test)]
mod tests;
