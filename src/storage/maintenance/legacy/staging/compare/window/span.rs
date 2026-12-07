use super::super::Span;
use super::{Ascii, ByteSource, StagingIssue};

impl<'a> Ascii<'a> {
    pub(in crate::storage::maintenance::legacy::staging::compare) fn new(
        source: &'a dyn ByteSource,
        span: Span,
    ) -> Result<Self, StagingIssue> {
        let len = span
            .end
            .checked_sub(span.start)
            .ok_or(StagingIssue::Unknown)?;
        Ok(Self {
            source,
            start: span.start,
            len,
        })
    }
}
