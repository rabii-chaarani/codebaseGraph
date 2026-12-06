use super::Publication;
use {
    crate::storage::locks::LockMode, crate::storage::locks::WriterLease,
    crate::storage::maintenance::lifecycle::retirement::invalid,
    crate::storage::maintenance::lifecycle::retirement::observation::regular_identity,
    crate::storage::maintenance::lifecycle::retirement::DirectLayout,
    crate::storage::maintenance::lifecycle::retirement::NativeError,
};

impl Publication {
    pub(in crate::storage::maintenance::lifecycle::retirement::rebuild) fn verify_current(
        &self,
        layout: &DirectLayout,
        writer: &WriterLease,
    ) -> Result<(), NativeError> {
        if !writer.verifies(&layout.writer_lock_path(), LockMode::Exclusive)?
            || regular_identity(layout.db_path())? != Some(self.database)
            || regular_identity(layout.manifest_path())? != Some(self.manifest)
        {
            return Err(invalid("direct_active_publication_changed"));
        }
        Ok(())
    }
}
