use super::{Parser, ReferenceIssue, TokenKind};

impl Parser<'_> {
    pub(super) fn string_array(&mut self) -> Result<(), ReferenceIssue> {
        loop {
            let token = self.token()?;
            if token.kind == TokenKind::ArrayEnd {
                return Ok(());
            }
            self.string(token)?;
        }
    }
}
