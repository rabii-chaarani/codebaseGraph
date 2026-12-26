use crate::error::NativeError;

use super::ArtifactRootProducerCapability;

mod cohort;
mod controls;

impl ArtifactRootProducerCapability<'_> {
    /// Recheck existing producer ownership without modifying the live controls.
    pub(crate) fn revalidate(&self) -> Result<bool, NativeError> {
        if !controls::current(self)? {
            return Ok(false);
        }
        let Some(cohort) = cohort::capture(self)? else {
            return Ok(false);
        };
        Ok(cohort.matches(self)? && self.root_use.is_current()? && self.activity.is_current()?)
    }
}
