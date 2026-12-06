use super::{ByteSource, NativeUnknown};

mod buffer;
mod literal;
mod matching;
mod numbers;
mod statistics;
mod text;
mod types;

pub(super) struct CatalogCursor<'a, S: ByteSource + ?Sized> {
    pub(super) source: &'a S,
    pub(super) at: u64,
    end: u64,
    bytes: [u8; 256],
    index: usize,
    filled: usize,
}

impl<'a, S: ByteSource + ?Sized> CatalogCursor<'a, S> {
    pub(super) fn new(source: &'a S, start: u64, end: u64) -> Result<Self, NativeUnknown> {
        // The catalog and metadata each provide their own byte range. Keep
        // every refill inside that range even if the source has more pages.
        if start > end || end > source.len() {
            return Err(NativeUnknown::InvalidRange);
        }
        Ok(Self {
            source,
            at: start,
            end,
            bytes: [0; 256],
            index: 0,
            filled: 0,
        })
    }

    pub(super) fn fail(&self, tag: u64) -> NativeUnknown {
        NativeUnknown::UnsupportedField {
            offset: self.at,
            tag,
        }
    }
}
