mod key;

mod metadata;

use super::{Parser, ReferenceIssue, Span};
use {
    crate::storage::maintenance::collection::references::parser::lexical::literal::span,
    crate::storage::maintenance::collection::references::parser::objects::fields::Field,
};

impl Parser<'_> {
    pub(super) fn read_member(
        &mut self,
        field: Field,
        spans: &mut [Span; 4],
    ) -> Result<bool, ReferenceIssue> {
        match field.index {
            Some(i @ 0..=3) => {
                self.string(field.value)?;
                spans[i] = span(field.value);
            }
            Some(4) => return self.matches_key(field.value),
            Some(i) => self.entry_metadata(i, field.value)?,
            None => self.skip(field.value)?,
        }
        Ok(false)
    }
}
