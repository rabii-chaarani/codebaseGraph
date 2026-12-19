use super::*;
impl DirectStore {
    /// A shared writer lease prevents journal creation between the clean
    /// probe and the last database read. Never upgrade while holding it.
    pub(crate) fn coordinated_read(&self) -> Result<WriterLease, NativeError> {
        let mut lease = super::super::open_locked(
            self.layout.writer_lock_path(),
            super::super::LockMode::Shared,
        )?;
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
