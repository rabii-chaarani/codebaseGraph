use super::{invalid, File, Header, NativeError, Record, BLOCK};
use std::io;
use {
    crate::storage::maintenance::lifecycle::retirement::marker::codec::record::encode_record,
    crate::storage::maintenance::lifecycle::retirement::marker::slots::read::read_block,
};

pub(super) fn write(file: &mut File, header: Header, record: Record) -> Result<(), NativeError> {
    let slot = ((record.generation - 1) % 2) as usize;
    let bytes = encode_record(header, record);
    let offset = ((slot + 1) * BLOCK) as u64;
    io::Seek::seek(file, io::SeekFrom::Start(offset))?;
    io::Write::write_all(file, &bytes)?;
    file.sync_all()?;
    if read_block(file, offset)? != bytes {
        return Err(invalid("direct_marker_readback_changed"));
    }
    Ok(())
}
