use super::{
    json::{JsonToken, TokenKind},
    shape::Shape,
    Scanner, StagingIssue,
};
use crate::storage::maintenance::inspection::validation::NumberKind;

impl Shape {
    pub(super) fn observe(
        &mut self,
        scan: &Scanner<'_>,
        token: JsonToken,
    ) -> Result<(), StagingIssue> {
        match token.kind {
            TokenKind::String { key: true, .. } => self.key(scan, token),
            TokenKind::ObjectStart | TokenKind::ArrayStart => self.enter(),
            TokenKind::ObjectEnd | TokenKind::ArrayEnd => self.leave(),
            TokenKind::String { key: false, .. } => self.value(scan, token),
            TokenKind::Number => {
                self.noncanonical_value()?;
                scan.number(token, NumberKind::Value)
            }
            _ => self.noncanonical_value(),
        }
    }
}
