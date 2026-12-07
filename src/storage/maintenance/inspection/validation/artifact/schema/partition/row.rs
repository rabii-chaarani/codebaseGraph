use super::Scanner;
use crate::storage::maintenance::inspection::validation::{ByteSource, TokenKind, ValidationIssue};

mod edge;
mod node;
mod project;

impl<S: ByteSource + ?Sized> Scanner<'_, S> {
    pub(in crate::storage::maintenance::inspection::validation::artifact) fn rows(
        &mut self,
        edge: bool,
    ) -> Result<u64, ValidationIssue> {
        self.expect(TokenKind::ArrayStart)?;
        let mut count = 0u64;
        while self.peek()?.kind != TokenKind::ArrayEnd {
            if edge {
                edge::read(self, count)?;
            } else {
                node::read(self, count)?;
            }
            count = count.checked_add(1).ok_or(ValidationIssue::Overflow)?;
        }
        self.token()?;
        Ok(count)
    }
}
