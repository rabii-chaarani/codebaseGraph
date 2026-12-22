use std::io::{self, BufRead, BufReader, Read};

mod blocks;
mod encode;
mod header;
mod stream;
pub(in crate::artifact_store) use encode::write;

// Incompatible writers require a new key version.
const WINDOW_LOG: u32 = 21;
pub(crate) const WORKING_BYTES: usize = 4 * 1024 * 1024;
pub(crate) const MAGIC: &[u8] = b"\x28\xb5\x2f\xfd";

pub(crate) struct Frame<R: BufRead> {
    decoder: zstd_native::Decoder<BufReader<blocks::Blocks<R>>>,
    remaining: u64,
}

fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}
