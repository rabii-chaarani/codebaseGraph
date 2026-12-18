use super::*;
use fs2::FileExt;
impl Retirement {
    pub(super) fn validate_state(&self) -> Result<(), String> {
        if !self.state.try_exists().map_err(error)? {
            return Ok(());
        }
        let state: Value = serde_json::from_str(&config::read(&self.state)?).map_err(error)?;
        if state["endpoint"] != self.url || state["service_id"] != self.id {
            return Err("Unrecognized legacy service state".into());
        }
        Ok(())
    }
}
mod clear;
