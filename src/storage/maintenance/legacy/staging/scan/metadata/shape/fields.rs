use super::super::super::super::validation;
use super::super::{json::JsonToken, Scanner, StagingIssue};
use super::{Shape, Span};
use std::cmp::Ordering;

impl Shape {
    pub(in crate::storage::maintenance::legacy::staging::scan::metadata) fn key(
        &mut self,
        scan: &Scanner<'_>,
        token: JsonToken,
    ) -> Result<(), StagingIssue> {
        let span = Span {
            start: token.start,
            end: token.end,
        };
        let prior = &mut self.prior[self.depth - 1];
        if let Some(previous) = *prior {
            if validation::compare_decoded_spans(
                scan.source,
                previous,
                scan.source,
                span,
                scan.memory,
            )? != Ordering::Less
            {
                return Err(StagingIssue::Unknown);
            }
        }
        *prior = Some(span);
        self.pending = self.depth == 1 && scan.literal(span, b"canonical_key")?;
        Ok(())
    }

    pub(in crate::storage::maintenance::legacy::staging::scan::metadata) fn value(
        &mut self,
        scan: &Scanner<'_>,
        token: JsonToken,
    ) -> Result<(), StagingIssue> {
        if self.pending {
            if self.canonical.is_some() {
                return Err(StagingIssue::Unknown);
            }
            self.canonical = Some(scan.string(token)?);
            self.pending = false;
        }
        Ok(())
    }
}
