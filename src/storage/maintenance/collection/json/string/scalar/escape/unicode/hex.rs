use std::io::Read;
use {
    crate::storage::maintenance::collection::json::JsonFailure,
    crate::storage::maintenance::collection::json::MaintenanceJsonReader,
};

impl<R: Read> MaintenanceJsonReader<R> {
    pub(super) fn hex4(&mut self) -> Result<u32, JsonFailure> {
        let mut value = 0;
        for _ in 0..4 {
            let digit = match self.byte(true)? {
                b @ b'0'..=b'9' => b - b'0',
                b @ b'a'..=b'f' => b - b'a' + 10,
                b @ b'A'..=b'F' => b - b'A' + 10,
                _ => return Err(JsonFailure::Malformed),
            };
            value = value * 16 + u32::from(digit);
        }
        Ok(value)
    }
}
