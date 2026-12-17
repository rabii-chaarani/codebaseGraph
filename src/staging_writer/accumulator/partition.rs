use super::*;
impl StagingAccumulator {
    pub(crate) fn add_partition(&mut self, partition: &GraphPartition) {
        self.add_partition_filtered(partition, &BTreeSet::new(), &BTreeSet::new());
    }

    pub(crate) fn add_partition_filtered(
        &mut self,
        partition: &GraphPartition,
        retained_nodes: &BTreeSet<String>,
        retained_edges: &BTreeSet<String>,
    ) {
        if self.pending_error.is_some() {
            return;
        }

        self.pending_error = self
            .nodes(partition, retained_nodes)
            .and_then(|()| self.edges(partition, retained_edges))
            .err();
    }
    pub(super) fn push_raw(&mut self, record: &RawRecord) -> Result<(), NativeError> {
        self.raw_records
            .as_mut()
            .ok_or_else(|| {
                NativeError::InvalidInput("staging record spool was not initialized".to_string())
            })?
            .push(record)
    }
}

pub(super) fn take_source_order(next: &mut u64) -> Result<u64, NativeError> {
    let order = *next;
    *next = order
        .checked_add(1)
        .ok_or_else(|| NativeError::InvalidInput("staging source order overflow".into()))?;
    Ok(order)
}
