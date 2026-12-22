use super::super::super::FileSource;
use super::*;
use std::io::Write;

impl<'a> Spool<'a> {
    pub(in crate::storage::maintenance::legacy::association) fn open(
        physical: &dyn ByteSource,
        memory: &CleanupMemory,
        cancel: &'a dyn Fn() -> bool,
    ) -> Result<Option<Self>, ValidationIssue> {
        let Some(decoded) = Decoded::replay(physical, memory, cancel)? else {
            return Ok(None);
        };
        let file = inflate(decoded.source.cursor.into_inner(), cancel)?;
        Ok(Some(Self {
            primary: Primary::new(),
            source: file,
            len: decoded.len,
            cancel,
        }))
    }
}
mod inflate;
mod private;

use inflate::inflate;
mod source;
