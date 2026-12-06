mod facts;
mod frame;
mod root;

use super::{JsonFailure, JsonToken, MaintenanceJsonReader};
use std::io::Read;

impl<R: Read> MaintenanceJsonReader<R> {
    fn next_inner(&mut self) -> Result<Option<JsonToken>, JsonFailure> {
        loop {
            self.whitespace()?;
            let start = self.offset;
            if self.depth == 0 {
                return self.read_root().map(|token| {
                    token.map(|kind| JsonToken {
                        start,
                        end: self.offset,
                        kind,
                    })
                });
            }
            if let Some(kind) = self.read_frame()? {
                return Ok(Some(JsonToken {
                    start,
                    end: self.offset,
                    kind,
                }));
            }
        }
    }
}
