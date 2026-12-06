use super::{JsonToken, Parser, ReferenceIssue, TokenKind};

impl Parser<'_> {
    pub(in crate::storage::maintenance::collection::references::parser) fn skip(
        &mut self,
        t: JsonToken,
    ) -> Result<(), ReferenceIssue> {
        let mut depth = usize::from(matches!(
            t.kind,
            TokenKind::ObjectStart | TokenKind::ArrayStart
        ));
        while depth > 0 {
            match self.token()?.kind {
                TokenKind::ObjectStart | TokenKind::ArrayStart => depth += 1,
                TokenKind::ObjectEnd | TokenKind::ArrayEnd => depth -= 1,
                _ => {}
            }
        }
        Ok(())
    }
}
