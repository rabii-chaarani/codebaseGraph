use super::{ByteSource, SpanReader};
use std::io::{self, Read};

impl<S: ByteSource + ?Sized> Read for SpanReader<'_, S> {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        let mut count = 0;
        for byte in output {
            match self.next().map_err(|_| io::ErrorKind::InvalidData)? {
                Some(value) => {
                    *byte = value;
                    count += 1;
                }
                None => break,
            }
        }
        Ok(count)
    }
}
