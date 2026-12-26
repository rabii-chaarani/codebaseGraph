use super::super::{Span, StagingIssue};
use super::Scanner;
use crate::storage::maintenance::collection::json::{JsonToken, TokenKind};

impl Scanner<'_> {
    pub(in crate::storage::maintenance::legacy::staging) fn token(
        &mut self,
    ) -> Result<JsonToken, StagingIssue> {
        if (self.cancel)() {
            return Err(StagingIssue::Cancelled);
        }
        let mut token = self.reader.next_token()?.ok_or(StagingIssue::Unknown)?;
        if let Some(base) = self.adjustment {
            token.start = token.start.checked_add(base).ok_or(StagingIssue::Unknown)?;
            token.end = token.end.checked_add(base).ok_or(StagingIssue::Unknown)?;
        }
        Ok(token)
    }
    pub(in crate::storage::maintenance::legacy::staging::scan) fn string(
        &self,
        t: JsonToken,
    ) -> Result<Span, StagingIssue> {
        if matches!(t.kind, TokenKind::String { key: false, .. }) {
            Ok(Span {
                start: t.start,
                end: t.end,
            })
        } else {
            Err(StagingIssue::Unknown)
        }
    }
}
