mod guards;

use super::DirectStore;
use crate::error::NativeError;
use crate::storage::locks::WriterLease;
use std::fs;

impl DirectStore {
    pub(crate) fn ensure_not_retired(&self) -> Result<(), NativeError> {
        use {
            crate::storage::maintenance::lifecycle::retirement::observe_direct,
            crate::storage::maintenance::lifecycle::retirement::DirectDisposition,
        };
        if matches!(
            observe_direct(&self.layout),
            Ok(DirectDisposition::Retiring | DirectDisposition::Retired)
        ) {
            return Err(NativeError::InvalidInput(
                "direct graph destination was retired; rebuild required with an explicit full materialization".into(),
            ));
        }
        // Missing, unreadable or untrusted optional lifecycle metadata supplies
        // no cleanup authority and must not block an otherwise committed read.
        Ok(())
    }

    pub(crate) fn begin_read(&self) -> Result<WriterLease, NativeError> {
        let mut writer_lease = self.open_writer_lock()?;
        self.ensure_not_retired()?;
        // A committed reader only needs its lifetime guards. Registration is
        // producer overlap evidence; creating or repairing it is not required
        // to serve an existing pair and cannot establish cleanup eligibility.
        self.retain_database_guards(&mut writer_lease)?;
        // No transaction journal means the committed pair needs no replay.
        // Optional residue and phase inventories belong to the joined janitor,
        // not this ordinary-read path. An uncertain journal remains required.
        match fs::symlink_metadata(self.layout.journal_path()) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return writer_lease.relock_shared();
            }
            Err(error) => return Err(error.into()),
            Ok(_) => {}
        }
        self.recover_with_lock()?;
        writer_lease.relock_shared()
    }
}

impl DirectStore {
    /// A shared writer lease prevents journal creation between the clean
    /// probe and the last database read. Never upgrade while holding it.
    pub(crate) fn coordinated_read(&self) -> Result<WriterLease, NativeError> {
        let mut lease =
            super::open_locked(self.layout.writer_lock_path(), super::LockMode::Shared)?;
        self.ensure_not_retired()?;
        match fs::symlink_metadata(self.layout.journal_path()) {
            Ok(_) => {
                drop(lease);
                self.begin_read()
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                self.retain_database_guards(&mut lease)?;
                Ok(lease)
            }
            Err(e) => Err(e.into()),
        }
    }
}
