use super::{SpanReader, StringReader};
use crate::storage::maintenance::inspection::projection::ProjectionFailure;
use std::fs::File;

impl<'a> StringReader<'a> {
    pub(in crate::storage::maintenance::inspection::projection::decode) fn new(
        file: &'a File,
        start: u64,
        end: u64,
    ) -> Result<Self, ProjectionFailure> {
        Ok(Self {
            input: SpanReader::new(file, start, end)?,
            buffer: [0; 512],
            cursor: 0,
            filled: 0,
        })
    }

    pub(in crate::storage::maintenance::inspection::projection::decode) fn consumed(&self) -> u64 {
        self.input.offset - (self.filled - self.cursor) as u64
    }
}
