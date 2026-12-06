use super::{Parser, ReferenceIssue, Span};
use crate::storage::maintenance::inspection::validation::compare_decoded_spans;
use std::cmp::Ordering;

impl Parser<'_> {
    pub(super) fn record_context(&mut self, context: [Span; 4]) -> Result<(), ReferenceIssue> {
        if let Some(previous) = self.context {
            for (left, right) in previous.into_iter().zip(context) {
                if compare_decoded_spans(self.source, left, self.source, right, self.memory)?
                    != Ordering::Equal
                {
                    return Err(ReferenceIssue::Unknown);
                }
            }
        }
        self.context = Some(context);
        Ok(())
    }
}
