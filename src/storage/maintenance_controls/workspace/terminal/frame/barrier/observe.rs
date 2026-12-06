use super::{absent, directory, record, FixedControlError, TerminalBarrierDirectory};
use crate::storage::locks::FixedControlScratch;
use std::path::Path;

impl TerminalBarrierDirectory {
    pub(in super::super) fn observe(
        root: &Path,
        record: &Path,
        scratch: &mut FixedControlScratch,
    ) -> Result<Self, FixedControlError> {
        let path = record::path(root, record, scratch)?;
        match directory::open(&path, scratch) {
            Ok(pin) => Ok(Self::Present {
                identity: directory::identity(&pin)?,
                path,
                _pin: pin,
            }),
            Err(FixedControlError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
                absent::capture(&path, scratch)
            }
            Err(error) => Err(error),
        }
    }
}
