use super::StringReader;
use crate::storage::maintenance::inspection::projection::ProjectionFailure;
use std::io::Read;

impl StringReader<'_> {
    pub(in crate::storage::maintenance::inspection::projection::decode) fn byte(
        &mut self,
    ) -> Result<u8, ProjectionFailure> {
        if self.cursor == self.filled {
            self.filled = self.input.read(&mut self.buffer)?;
            self.cursor = 0;
            if self.filled == 0 {
                return Err(ProjectionFailure::InvalidString);
            }
        }
        let byte = self.buffer[self.cursor];
        self.cursor += 1;
        Ok(byte)
    }
}
