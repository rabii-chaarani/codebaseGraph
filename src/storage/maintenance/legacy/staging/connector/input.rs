mod line;
mod open;
mod read;

pub(super) use line::Line;
#[cfg(test)]
pub(super) use line::LINE_BYTES;

use super::super::Source;
use sha2::Sha256;

pub(super) struct Csv<'a> {
    source: &'a Source<'a>,
    bytes: [u8; 4096],
    cursor: usize,
    filled: usize,
    loaded: u64,
    pub(in crate::storage::maintenance::legacy::staging::connector) offset: u64,
    pub(in crate::storage::maintenance::legacy::staging::connector) hash: Sha256,
    cancel: &'a dyn Fn() -> bool,
}
