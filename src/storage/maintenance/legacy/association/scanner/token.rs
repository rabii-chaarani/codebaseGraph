use crate::storage::maintenance::collection::json::JsonToken;
use crate::storage::maintenance::legacy::association::LegacyIssue;
use crate::storage::maintenance::legacy::association::Scanner;

impl<'a> Scanner<'a> {
    pub(in crate::storage::maintenance::legacy::association) fn token(
        &mut self,
    ) -> Result<JsonToken, LegacyIssue> {
        if (self.cancel)() {
            return Err(LegacyIssue::Cancelled);
        }
        let mut t = self.reader.next_token()?.ok_or(LegacyIssue::Unknown)?;
        t.start += self.offset();
        t.end += self.offset();
        Ok(t)
    }

    // All current Scanner instances start at zero. Nested-range cursors below
    // retain their explicit base, rather than rebadging parser-relative spans.
    pub(in crate::storage::maintenance::legacy::association) fn offset(&self) -> u64 {
        self.base
    }
}
