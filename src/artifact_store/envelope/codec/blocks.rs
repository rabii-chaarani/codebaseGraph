use super::*;

// The standard decoder accepts concatenated frames. Limit its input to the
// first frame, including its mandatory four-byte checksum (RFC 8878 §3.1).
pub(super) struct Blocks<R> {
    input: R,
    left: usize,
    last: bool,
    header: [u8; 3],
    sent: usize,
}

impl<R: BufRead> Blocks<R> {
    pub(super) fn new(input: R, left: usize) -> Self {
        Self {
            input,
            left,
            last: false,
            header: [0; 3],
            sent: 3,
        }
    }
}
mod header;
mod read;
