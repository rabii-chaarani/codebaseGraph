use std::io::Read;
use {
    crate::storage::maintenance::collection::json::JsonFailure,
    crate::storage::maintenance::collection::json::MaintenanceJsonReader,
};

impl<R: Read> MaintenanceJsonReader<R> {
    pub(super) fn integer(&mut self) -> Result<(), JsonFailure> {
        if self.peek()? == Some(b'-') {
            self.byte(true)?;
        }
        match self.byte(true)? {
            b'0' => Ok(()),
            b'1'..=b'9' => self.digits(),
            _ => Err(JsonFailure::Malformed),
        }
    }
}
