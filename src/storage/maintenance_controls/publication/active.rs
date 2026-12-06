use super::super::{invalid_control_io, BINDING_NAME, PAYLOAD_BYTES, SELECTOR_NAME};
use super::RootPublicationLease;
use crate::error::NativeError;

mod binding;
mod read;
mod selector;
mod slot;

impl RootPublicationLease<'_, '_> {
    pub(crate) fn revalidate_existing(&self) -> Result<bool, NativeError> {
        if !self.usable || !self.capability.revalidate()? {
            return Ok(false);
        }
        let named = self.directory.open_readonly_file(SELECTOR_NAME)?;
        let binding = self.directory.open_readonly_file(BINDING_NAME)?;
        if !binding::matches(self, &binding)? {
            return Ok(false);
        }
        selector::matches(self, &named)
    }
}
