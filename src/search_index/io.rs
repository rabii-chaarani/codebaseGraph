use crate::error::NativeError;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
mod header;
pub(super) use header::{read_magic, write_magic};
mod number;
pub(super) use number::{read_u32, read_u64, write_u32, write_u64};
mod document;
pub(super) use document::write_document;
mod record;
pub(super) use record::read_document_at;
mod stat;
pub(super) use stat::write_document_stat;
mod layer;
pub(super) use layer::read_document_stat_at;
mod term;
pub(super) use term::write_lexicon_entry;
mod term_bytes;
pub(super) use term_bytes::read_term_bytes;
mod lexicon;
pub(super) use lexicon::read_lexicon_entry;
mod digest;
pub(super) use digest::sha256_file;

#[cfg(test)]
#[test]
fn little_endian_integer_round_trip() {
    let mut bytes = Vec::new();
    number::write_u32(&mut bytes, 0x12345678).unwrap();
    assert_eq!(bytes, [0x78, 0x56, 0x34, 0x12]);
    assert_eq!(number::read_u32(&mut bytes.as_slice()).unwrap(), 0x12345678);
}

fn read_optional_u32(reader: &mut impl Read) -> Result<Option<u32>, NativeError> {
    let mut bytes = [0_u8; 4];
    match reader.read_exact(&mut bytes) {
        Ok(()) => Ok(Some(u32::from_le_bytes(bytes))),
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => Ok(None),
        Err(error) => Err(error.into()),
    }
}
