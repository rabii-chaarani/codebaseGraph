mod guards;

use super::DirectStore;
#[cfg(test)]
use crate::error::NativeError;
#[cfg(test)]
use crate::storage::locks::WriterLease;
#[cfg(test)]
use std::fs;

impl DirectStore {
    #[cfg(test)]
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

    #[cfg(test)]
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
                return writer_lease.finish_direct_read();
            }
            Err(error) => return Err(error.into()),
            Ok(_) => {}
        }
        self.recover_with_lock()?;
        writer_lease.finish_direct_read()
    }
}

#[cfg(test)]
mod coordinated;
