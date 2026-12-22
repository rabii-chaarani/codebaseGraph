use super::*;

pub(super) fn open<'a>(
    physical: &'a dyn ByteSource,
    cancel: &'a dyn Fn() -> bool,
) -> Result<Stream<'a>, ValidationIssue> {
    let input = Input {
        physical,
        offset: 0,
        cancel,
    };
    Frame::open(BufReader::with_capacity(PAGE, input)).map_err(issue)
}

impl Read for Input<'_> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        if (self.cancel)() {
            return Err(failure(ValidationIssue::Cancelled));
        }
        let n = self.physical.read_at(self.offset, bytes).map_err(failure)?;
        self.offset = self
            .offset
            .checked_add(n as u64)
            .ok_or(io::ErrorKind::InvalidData)?;
        if n == 0 && self.offset != self.physical.len() {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        Ok(n)
    }
}

mod error;
use error::failure;
pub(super) use error::issue;
mod probe;
pub(super) use probe::compressed;
