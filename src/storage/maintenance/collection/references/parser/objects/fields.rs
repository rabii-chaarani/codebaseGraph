use super::{JsonToken, Parser, ReferenceIssue, TokenKind};

pub(in crate::storage::maintenance::collection::references::parser::objects) struct Field {
    pub(super) index: Option<usize>,
    pub(super) value: JsonToken,
}

impl Parser<'_> {
    pub(super) fn next_field(
        &mut self,
        names: &[&[u8]],
        seen: &mut u16,
    ) -> Result<Option<Field>, ReferenceIssue> {
        let key = self.token()?;
        if key.kind == TokenKind::ObjectEnd {
            return Ok(None);
        }
        let index = self.field(key, names)?;
        let value = self.token()?;
        if let Some(i) = index {
            if *seen & (1 << i) != 0 {
                return Err(ReferenceIssue::Unknown);
            }
            *seen |= 1 << i;
        }
        Ok(Some(Field { index, value }))
    }
}
