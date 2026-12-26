mod initialize;

use super::{DirectLayout, NativeError, WriterLease};
use std::{fs::File, io};
use {
    crate::storage::locks::RootedDirectory,
    crate::storage::maintenance::lifecycle::retirement::invalid,
    crate::storage::maintenance::lifecycle::retirement::marker::bound_header,
    crate::storage::maintenance::lifecycle::retirement::marker::codec::header::Header,
};

pub(super) fn open(
    layout: &DirectLayout,
    writer: &WriterLease,
    anchor: &RootedDirectory,
    name: &[u8],
    key: [u8; 64],
) -> Result<(File, Header), NativeError> {
    match anchor.open_existing(name) {
        Ok(mut file) => {
            let header = bound_header(anchor, layout, &mut file, key)?
                .ok_or_else(|| invalid("direct_marker_unknown_preserved"))?;
            Ok((file, header))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let mut file = anchor.create_new(name)?;
            let header = initialize::write(&mut file, anchor, writer, key)?;
            Ok((file, header))
        }
        Err(error) => Err(error.into()),
    }
}
