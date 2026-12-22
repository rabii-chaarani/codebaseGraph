use super::*;

impl<R: BufRead> Frame<R> {
    pub(crate) fn open(mut input: R) -> io::Result<Self> {
        let header = zstd_native::FrameHeader::parse(input.fill_buf()?).map_err(|_| invalid())?;
        if !header.has_checksum || header.dict_id != 0 || header.window_size > 1 << WINDOW_LOG {
            return Err(invalid());
        }
        let remaining = header
            .content_size
            .filter(|n| (1..=isize::MAX as u64).contains(n))
            .ok_or_else(invalid)?;
        let blocks = blocks::Blocks::new(input, header.header_size);
        let mut decoder = zstd_native::Decoder::new(blocks);
        decoder.set_window_log_max(WINDOW_LOG);
        Ok(Self { decoder, remaining })
    }

    pub(crate) fn remaining(&self) -> u64 {
        self.remaining
    }
}
