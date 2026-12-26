use super::super::super::StagingIssue;
use super::{Csv, Sha256, Source};
use sha2::Digest;

impl<'a> Csv<'a> {
    pub(in crate::storage::maintenance::legacy::staging::connector) fn new(
        source: &'a Source<'a>,
        offset: u64,
        cancel: &'a dyn Fn() -> bool,
    ) -> Self {
        Self {
            source,
            bytes: [0; 4096],
            cursor: 0,
            filled: 0,
            loaded: offset,
            offset,
            hash: Sha256::new(),
            cancel,
        }
    }

    pub(in crate::storage::maintenance::legacy::staging::connector) fn header(
        &mut self,
    ) -> Result<(), StagingIssue> {
        for byte in b"from_id,to_id,role\r\n" {
            if self.byte()? != Some(*byte) {
                return Err(StagingIssue::Unknown);
            }
        }
        Ok(())
    }
}
