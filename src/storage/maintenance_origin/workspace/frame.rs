pub(super) mod image;
mod read;
mod write;

pub(in crate::storage::maintenance_origin) use read::decode;

const CHECKSUM: usize = 992;

pub(in crate::storage::maintenance_origin) use write::encode;
