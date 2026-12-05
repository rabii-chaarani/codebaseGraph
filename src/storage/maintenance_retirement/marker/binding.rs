use super::{
    anchor::named_writer,
    codec::header::{decode_header, Header},
    slots::read::read_block,
};
use crate::{
    error::NativeError,
    storage::{
        locks::{file_identity, RootedDirectory},
        maintenance_retirement::{DirectLayout, BLOCK},
    },
};
use std::fs::File;

pub(in crate::storage::maintenance_retirement) fn bound_header(
    anchor: &RootedDirectory,
    layout: &DirectLayout,
    file: &mut File,
    key: [u8; 64],
) -> Result<Option<Header>, NativeError> {
    if file.metadata()?.len() < BLOCK as u64 {
        return Ok(None);
    }
    let Some(header) = decode_header(&read_block(file, 0)?) else {
        return Ok(None);
    };
    if header.root != anchor.identity()
        || header.writer != named_writer(anchor, layout)?
        || header.control != file_identity(file)?
        || header.key != key
    {
        return Ok(None);
    }
    Ok(Some(header))
}
