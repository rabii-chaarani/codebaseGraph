use super::{JsonToken, Nesting, TokenKind, ValidationIssue};

impl Nesting<'_> {
    pub(in super::super) fn enter(&mut self, token: JsonToken) -> Result<(), ValidationIssue> {
        self.previous[self.depth] = None;
        self.objects[self.depth] = if token.kind == TokenKind::ObjectStart {
            Some(
                token
                    .start
                    .checked_add(2)
                    .ok_or(ValidationIssue::Overflow)?,
            )
        } else {
            None
        };
        self.depth += 1;
        Ok(())
    }
}
