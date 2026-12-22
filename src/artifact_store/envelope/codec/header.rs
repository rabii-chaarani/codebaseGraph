use super::*;

impl<R: BufRead> Frame<R> {
    pub(crate) fn open(mut input: R) -> io::Result<Self> {
        let (prefix, size) = prefix(&mut input)?;
        let header = zstd_native::FrameHeader::parse(&prefix[..size]).map_err(|_| invalid())?;
        if header.window_size > 1 << WINDOW_LOG {
            return Err(invalid());
        }
        let remaining = header
            .content_size
            .filter(|n| (1..=isize::MAX as u64).contains(n))
            .ok_or_else(invalid)?;
        let blocks = io::Cursor::new(prefix)
            .take(size as u64)
            .chain(blocks::Blocks::new(input));
        let mut decoder = zstd_native::Decoder::new(blocks);
        decoder.set_window_log_max(WINDOW_LOG);
        Ok(Self { decoder, remaining })
    }

    pub(crate) fn remaining(&self) -> u64 {
        self.remaining
    }
}

// RFC 8878 §3.1.1.1. Read exactly the header even on fragmented inputs.
// Cache frames always include the content size and omit dictionary IDs.
fn prefix(input: &mut impl Read) -> io::Result<([u8; 14], usize)> {
    let mut bytes = [0; 14];
    input.read_exact(&mut bytes[..5])?;
    let flags = bytes[4];
    // Reserved bits clear, checksum set, dictionary ID absent.
    if flags & 0x1f != 4 {
        return Err(invalid());
    }
    let single = flags & 0x20 != 0;
    let size = 5 + usize::from(!single) + [usize::from(single), 2, 4, 8][(flags >> 6) as usize];
    input.read_exact(&mut bytes[5..size])?;
    Ok((bytes, size))
}
