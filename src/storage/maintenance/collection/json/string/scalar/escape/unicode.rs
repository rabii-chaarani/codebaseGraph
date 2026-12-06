mod hex;

use std::io::Read;
use {
    crate::storage::maintenance::collection::json::JsonFailure,
    crate::storage::maintenance::collection::json::MaintenanceJsonReader,
};

impl<R: Read> MaintenanceJsonReader<R> {
    pub(super) fn unicode_scalar(&mut self) -> Result<char, JsonFailure> {
        let first = self.hex4()?;
        let code = if (0xd800..=0xdbff).contains(&first) {
            self.read_surrogate_pair(first)?
        } else {
            first
        };
        char::from_u32(code).ok_or(JsonFailure::Malformed)
    }

    fn read_surrogate_pair(&mut self, first: u32) -> Result<u32, JsonFailure> {
        self.expected(b'\\')?;
        self.expected(b'u')?;
        let low = self.hex4()?;
        if !(0xdc00..=0xdfff).contains(&low) {
            return Err(JsonFailure::Malformed);
        }
        Ok(0x10000 + ((first - 0xd800) << 10) + low - 0xdc00)
    }
}
