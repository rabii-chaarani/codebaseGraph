use crate::storage::maintenance::{
    collection::json::{JsonToken, TokenKind},
    inspection::validation::Span,
    legacy::association::{LegacyIssue, Scanner},
};

impl<'a> Scanner<'a> {
    pub(in crate::storage::maintenance::legacy::association) fn skip(
        &mut self,
        t: JsonToken,
    ) -> Result<Span, LegacyIssue> {
        let mut depth = usize::from(matches!(
            t.kind,
            TokenKind::ObjectStart | TokenKind::ArrayStart
        ));
        let mut end = t.end;
        while depth > 0 {
            let next = self.token()?;
            end = next.end;
            match next.kind {
                TokenKind::ObjectStart | TokenKind::ArrayStart => depth += 1,
                TokenKind::ObjectEnd | TokenKind::ArrayEnd => depth -= 1,
                _ => {}
            }
        }
        Ok(Span {
            start: t.start,
            end,
        })
    }
}
