use std::io;

use std::io::Read;
use {
    crate::storage::maintenance::collection::json::JsonFailure,
    crate::storage::maintenance::collection::json::MaintenanceJsonReader,
};

impl<R: Read> MaintenanceJsonReader<R> {
    pub(in crate::storage::maintenance::collection::json) fn peek(
        &mut self,
    ) -> Result<Option<u8>, JsonFailure> {
        if self.cursor == self.filled {
            loop {
                match self.input.read(self.buffer.as_mut_slice()) {
                    Ok(n) => {
                        self.cursor = 0;
                        self.filled = n;
                        break;
                    }
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) => return Err(JsonFailure::Io(e.kind())),
                }
            }
        }
        Ok((self.cursor < self.filled).then(|| self.buffer.as_slice()[self.cursor]))
    }
}
