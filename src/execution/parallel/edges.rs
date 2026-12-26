use super::*;
pub(super) fn add(mut bytes: u64, partition: &partition_builder::GraphPartition) -> Option<u64> {
    for edge in &partition.edges {
        bytes = checked_add_strings(
            bytes,
            [
                &edge.id,
                &edge.edge_type,
                &edge.source_id,
                &edge.target_id,
                &edge.kind,
            ],
        )?;
        if let Some(field_name) = &edge.field_name {
            bytes = bytes.checked_add(field_name.len() as u64)?;
        }
    }
    Some(bytes)
}
