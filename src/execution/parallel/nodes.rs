use super::*;
pub(super) fn add(mut bytes: u64, partition: &partition_builder::GraphPartition) -> Option<u64> {
    for node in &partition.nodes {
        bytes = checked_add_strings(
            bytes,
            [
                &node.id,
                &node.table,
                &node.label,
                &node.kind,
                &node.language,
                &node.path,
                &node.qualified_name,
                &node.scope_id,
                &node.tree_sitter_node_type,
                &node.capture_name,
                &node.summary,
            ],
        )?;
        if let Some(grammar_version) = &node.grammar_version {
            bytes = bytes.checked_add(grammar_version.len() as u64)?;
        }
    }
    Some(bytes)
}
