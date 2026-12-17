use super::*;
impl TransientPartition {
    pub(super) fn open_created(&self) -> Result<File, NativeError> {
        use crate::storage::locks::{self, RootedDirectory};
        let parent = RootedDirectory::open_readonly_root(self.path.parent().unwrap(), self.parent)?;
        let file = parent.open_readonly_file(self.path.file_name().unwrap().as_encoded_bytes())?;
        if locks::file_identity(&file)? != self.identity
            || self
                .nonce
                .is_some_and(|nonce| locks::created_file_nonce(&file).ok().flatten() != Some(nonce))
        {
            return Err(NativeError::InvalidInput(
                "transient_artifact_creator_changed".into(),
            ));
        }
        if let Some(stamp) = self.stamp {
            stamp
                .recheck(&file)
                .map_err(|_| NativeError::InvalidInput("transient_artifact_changed".into()))?;
        }
        Ok(file)
    }
}
