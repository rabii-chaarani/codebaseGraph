use super::{invalid, File, Header, NativeError, Record, BLOCK};
use crate::storage::maintenance::lifecycle::retirement::marker::codec::record::decode_record;
use std::io::{Read, Seek, SeekFrom};

pub(in crate::storage::maintenance::lifecycle::retirement::marker) fn read_block(
    file: &mut File,
    offset: u64,
) -> std::io::Result<[u8; BLOCK]> {
    let mut bytes = [0; BLOCK];
    file.seek(SeekFrom::Start(offset))?;
    file.read_exact(&mut bytes)?;
    Ok(bytes)
}

pub(super) fn read_slot(
    file: &mut File,
    header: Header,
    offset: u64,
) -> Result<Option<Record>, NativeError> {
    let block = read_block(file, offset)?;
    if block.iter().all(|byte| *byte == 0) {
        return Ok(None);
    }
    let decoded = decode_record(header, &block)
        .ok_or_else(|| invalid("direct_marker_unknown_slot_preserved"))?;
    if decoded.generation == 0 {
        return Err(invalid("direct_marker_invalid_generation"));
    }
    Ok(Some(decoded))
}
