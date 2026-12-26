#[cfg(windows)]
use super::windows;
use super::{File, SpanReader};
use std::io;

impl<'a> SpanReader<'a> {
    pub(in crate::storage::maintenance::inspection::projection) fn new(
        file: &'a File,
        offset: u64,
        end: u64,
    ) -> io::Result<Self> {
        Ok(Self {
            file,
            #[cfg(windows)]
            independent: windows::reopen_exact(file)?,
            offset,
            end,
        })
    }
}
