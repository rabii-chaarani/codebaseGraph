mod member;

use super::{Parser, ReferenceIssue, Span, FIELDS};

impl Parser<'_> {
    pub(super) fn entry_context(&mut self) -> Result<Option<[Span; 4]>, ReferenceIssue> {
        let mut seen = 0u16;
        let mut spans = [Span { start: 0, end: 0 }; 4];
        let mut hit = false;
        while let Some(field) = self.next_field(FIELDS, &mut seen)? {
            hit |= self.read_member(field, &mut spans)?;
        }
        if seen & 15 != 15 {
            return Err(ReferenceIssue::Unknown);
        }
        Ok(hit.then_some(spans))
    }
}
