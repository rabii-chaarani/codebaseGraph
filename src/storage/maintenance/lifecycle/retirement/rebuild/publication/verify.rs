use super::Publication;
use crate::storage::{
    locks::{LockMode, WriterLease},
    maintenance::lifecycle::retirement::{
        invalid, observation::regular_identity, DirectLayout, NativeError,
    },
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
