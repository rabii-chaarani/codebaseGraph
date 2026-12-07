use super::{Parser, ReferenceIssue, TokenKind};

impl Parser<'_> {
    pub(super) fn string_map(&mut self) -> Result<(), ReferenceIssue> {
        let mut previous = None;
        loop {
            let key = self.token()?;
            if key.kind == TokenKind::ObjectEnd {
                return Ok(());
            }
            self.ordered(key, &mut previous)?;
            let value = self.token()?;
            self.string(value)?;
        }
    }
}
