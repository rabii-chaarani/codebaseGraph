use std::io::Read;
use {
    crate::storage::maintenance::collection::json::JsonFailure,
    crate::storage::maintenance::collection::json::MaintenanceJsonReader,
};

impl<R: Read> MaintenanceJsonReader<R> {
    pub(super) fn utf8_scalar(
        &mut self,
        first: u8,
        bytes: &mut [u8; 4],
    ) -> Result<usize, JsonFailure> {
        let len = match first {
            0xc2..=0xdf => 2,
            0xe0..=0xef => 3,
            0xf0..=0xf4 => 4,
            _ => return Err(JsonFailure::Malformed),
        };
        bytes[0] = first;
        for byte in &mut bytes[1..len] {
            *byte = self.byte(true)?;
        }
        std::str::from_utf8(&bytes[..len]).map_err(|_| JsonFailure::Malformed)?;
        Ok(len)
    }
}
