use super::super::Csv;
use super::{Line, StagingIssue, LINE_BYTES};

impl Csv<'_> {
    pub(in crate::storage::maintenance::legacy::staging::connector) fn next_line(
        &mut self,
    ) -> Result<Option<Line>, StagingIssue> {
        let start = self.offset;
        let Some(first) = self.byte()? else {
            return Ok(None);
        };
        let mut buffer = [0; LINE_BYTES];
        buffer[0] = first;
        let mut len = 1;
        loop {
            let next = self.byte()?.ok_or(StagingIssue::Unknown)?;
            if len == buffer.len() {
                return Err(StagingIssue::Unknown);
            }
            buffer[len] = next;
            len += 1;
            if next == b'\n' {
                return Ok(Some(Line { buffer, len, start }));
            }
        }
    }
}
