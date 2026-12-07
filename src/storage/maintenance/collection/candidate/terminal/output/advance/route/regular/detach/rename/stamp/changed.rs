use super::{created_file_nonce, Apply, File, FixedControlError, FixedControlKind, FixedFileStamp};

impl Apply<'_> {
    pub(in crate::storage::maintenance::collection::candidate::terminal::output::advance::route::regular::detach::rename) fn verify_own_rename(
        &self,
        file: &File,
    ) -> Result<(), FixedControlError> {
        let actual = FixedFileStamp::capture(file, FixedControlKind::File)?;
        let mut before = [0; 80];
        let mut after = [0; 80];
        self.work
            .payload
            .stamp
            .ok_or_else(Self::invalid)?
            .encode_checkpoint(&mut before);
        actual.encode_checkpoint(&mut after);
        if before[..64] != after[..64]
            || created_file_nonce(file)? != Some(self.work.origin.binding.operation)
        {
            return Err(Self::invalid());
        }
        Ok(())
    }
}
