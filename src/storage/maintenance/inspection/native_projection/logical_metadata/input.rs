use super::{ByteSource, Cell, ValidationIssue};
use std::io::{self, Read};

pub(super) struct LogicalRead<'a, S: ByteSource + ?Sized> {
    source: &'a S,
    at: u64,
    error: &'a Cell<Option<ValidationIssue>>,
}

impl<'a, S: ByteSource + ?Sized> LogicalRead<'a, S> {
    pub(super) fn new(source: &'a S, error: &'a Cell<Option<ValidationIssue>>) -> Self {
        Self {
            source,
            at: 0,
            error,
        }
    }

    fn terminal(&self, issue: ValidationIssue) -> io::Error {
        // The tokenizer retries Interrupted. Save the source issue for the
        // caller and terminate the tokenizer for cancellation or stale input.
        self.error.set(Some(issue));
        io::Error::from(io::ErrorKind::InvalidData)
    }
}

impl<S: ByteSource + ?Sized> Read for LogicalRead<'_, S> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let n = self
            .source
            .read_at(self.at, out)
            .map_err(|e| self.terminal(e))?;
        // Advance the logical offset only after the source reports success.
        self.at = self
            .at
            .checked_add(n as u64)
            .ok_or_else(|| self.terminal(ValidationIssue::Overflow))?;
        Ok(n)
    }
}
