use super::*;
impl Retirement {
    pub(in crate::api::lifecycle::mcp::migration::service) fn clear_state(
        &self,
    ) -> Result<(), String> {
        let lock = self.state.with_extension("lock");
        let _guard = if lock.try_exists().map_err(error)? {
            let file = fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&lock)
                .map_err(error)?;
            file.try_lock_exclusive().map_err(|_| {
                "The v4 daemon is still running. Stop it before retrying migration."
            })?;
            Some(file)
        } else {
            None
        };
        self.validate_state()?;
        if self.state.try_exists().map_err(error)? {
            fs::remove_file(&self.state).map_err(error)?;
        }
        Ok(())
    }
}
