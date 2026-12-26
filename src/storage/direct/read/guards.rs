use crate::error::NativeError;
use crate::storage::direct::DirectStore;
use crate::storage::locks::WriterLease;
use crate::storage::maintenance::lifecycle::ownership::DatabaseUseLease;

impl DirectStore {
    pub(in crate::storage::direct) fn retain_database_guards(
        &self,
        writer_lease: &mut WriterLease,
    ) -> Result<(), NativeError> {
        for resource in [self.layout.db_path(), self.layout.manifest_path()] {
            writer_lease.retain(DatabaseUseLease::acquire_shared(resource)?.into_lock()?);
        }
        Ok(())
    }
}
