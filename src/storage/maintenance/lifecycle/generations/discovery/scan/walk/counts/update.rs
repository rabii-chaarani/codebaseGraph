use super::Counts;

impl Counts {
    pub(in crate::storage::maintenance::lifecycle::generations::discovery::scan) fn empty() -> Self
    {
        Self {
            category_complete: true,
            ..Self::default()
        }
    }

    pub(in crate::storage::maintenance::lifecycle::generations::discovery::scan) fn inspect(
        &mut self,
    ) -> std::io::Result<()> {
        self.inspected = self
            .inspected
            .checked_add(1)
            .ok_or(std::io::ErrorKind::InvalidData)?;
        Ok(())
    }

    pub(in crate::storage::maintenance::lifecycle::generations::discovery::scan) fn unknown(
        &mut self,
    ) {
        self.unknown = self.unknown.saturating_add(1);
        self.category_complete = false;
    }
}
