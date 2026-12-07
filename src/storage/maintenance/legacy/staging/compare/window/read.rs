use super::{Ascii, StagingIssue};

impl Ascii<'_> {
    pub(in crate::storage::maintenance::legacy::staging::compare) fn read<'b>(
        &self,
        index: u64,
        buffer: &'b mut [u8; 128],
    ) -> Result<&'b [u8], StagingIssue> {
        let count = usize::try_from(self.len.saturating_sub(index).min(128)).unwrap();
        if count > 0
            && self
                .source
                .read_at(self.start + index, &mut buffer[..count])?
                != count
        {
            return Err(StagingIssue::Changed);
        }
        Ok(&buffer[..count])
    }
}
