use super::*;
impl Retirement {
    pub(in crate::api::lifecycle::mcp::migration) fn change(&self) -> Option<&Change> {
        self.manifest.as_ref()
    }
    pub(in crate::api::lifecycle::mcp::migration) fn retire(&self) -> Result<(), String> {
        if let Some(c) = self.change() {
            inspect::unchanged(c)?;
            manager::unregister(&self.id, &c.path)?;
        }
        self.clear_state()?;
        if let Some(c) = self.change() {
            inspect::unchanged(c)?;
            fs::remove_file(&c.path).map_err(error)?;
        }
        Ok(())
    }
}
