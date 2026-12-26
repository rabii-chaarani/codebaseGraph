use super::*;

impl Groups {
    pub(super) fn add_type(
        &mut self,
        types: &mut RecordFileWriter<ResolvedNodeType>,
        id: String,
        table: String,
    ) -> Result<(), NativeError> {
        if self
            .kind
            .as_ref()
            .is_some_and(|(current_id, _)| *current_id == id)
        {
            return Ok(());
        }

        self.flush_type(types)?;
        self.kind = Some((id, table));
        Ok(())
    }
    pub(super) fn flush_type(
        &mut self,
        node_types: &mut RecordFileWriter<ResolvedNodeType>,
    ) -> Result<(), NativeError> {
        if let Some((id, table)) = self.kind.take() {
            node_types.push(&ResolvedNodeType { id, table })?;
            self.count = self.count.checked_add(1).ok_or_else(|| {
                NativeError::InvalidInput("unique node count overflow".to_string())
            })?;
        }
        Ok(())
    }
}
