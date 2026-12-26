use super::*;
pub(super) fn partition_accounted_bytes(
    partition: &partition_builder::GraphPartition,
    source_bytes: u64,
) -> u64 {
    let source_working = source_bytes.saturating_mul(PARSE_WORKING_BYTES_PER_SOURCE_BYTE);
    let partition_bytes = estimate_partition_bytes(partition).unwrap_or(u64::MAX);
    partition_working_bytes(source_working, partition_bytes)
}

pub(super) fn partition_working_bytes(source_working: u64, partition_bytes: u64) -> u64 {
    source_working
        .checked_add(partition_bytes)
        .and_then(|bytes| bytes.checked_add(ARTIFACT_STREAM_WORKING_BYTES))
        .unwrap_or(u64::MAX)
}
fn estimate_partition_bytes(partition: &partition_builder::GraphPartition) -> Option<u64> {
    let mut bytes = (partition.nodes.len() as u64).checked_mul(NODE_BASE_BYTES)?;
    bytes = bytes.checked_add((partition.edges.len() as u64).checked_mul(EDGE_BASE_BYTES)?)?;

    let bytes = super::nodes::add(bytes, partition)?;
    super::edges::add(bytes, partition)
}

pub(super) fn checked_add_strings<const N: usize>(
    mut bytes: u64,
    strings: [&String; N],
) -> Option<u64> {
    for value in strings {
        bytes = bytes.checked_add(value.len() as u64)?;
    }
    Some(bytes)
}
