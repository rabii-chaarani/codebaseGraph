mod positioned;
mod sequential;
mod stamp;

use std::fs::File;

pub(super) use stamp::{file_stamp, recheck};

pub(in crate::storage::maintenance::legacy::staging) struct Source<'a> {
    pub(in crate::storage::maintenance::legacy::staging) file: &'a File,
    pub(in crate::storage::maintenance::legacy::staging) len: u64,
}
pub(in crate::storage::maintenance::legacy::staging) struct Sequential<'a> {
    pub(in crate::storage::maintenance::legacy::staging) source: &'a Source<'a>,
    pub(in crate::storage::maintenance::legacy::staging) offset: u64,
    pub(in crate::storage::maintenance::legacy::staging) prefix_array: bool,
    pub(in crate::storage::maintenance::legacy::staging) cancel: &'a dyn Fn() -> bool,
}
