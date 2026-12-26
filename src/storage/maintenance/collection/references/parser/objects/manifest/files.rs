use super::{Parser, ReferenceIssue, TokenKind};
use crate::storage::maintenance::collection::json::JsonToken;

impl Parser<'_> {
    pub(in crate::storage::maintenance::collection::references::parser::objects::manifest) fn files(
        &mut self,
        t: JsonToken,
    ) -> Result<(), ReferenceIssue> {
        // Historical array manifests deliberately remain unknown.
        if t.kind != TokenKind::ObjectStart {
            return Err(ReferenceIssue::Unknown);
        }
        let mut previous = None;
        loop {
            let k = self.token()?;
            if k.kind == TokenKind::ObjectEnd {
                break;
            }
            self.ordered(k, &mut previous)?;
            let v = self.token()?;
            self.entry(v)?;
        }
        Ok(())
    }
}
