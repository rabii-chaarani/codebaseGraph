use super::super::super::Scanner;
use crate::storage::maintenance::inspection::validation::{
    ByteSource, JoinEvent, JoinKind, TokenKind, ValidationIssue,
};

use super::order;

impl<S: ByteSource + ?Sized> Scanner<'_, S> {
    pub(in crate::storage::maintenance::inspection::validation::artifact) fn ids(
        &mut self,
        domain: u64,
    ) -> Result<(), ValidationIssue> {
        self.expect(TokenKind::ArrayStart)?;
        let mut previous = None;
        let mut count = 0u64;
        while self.peek()?.kind != TokenKind::ArrayEnd {
            let id = self.string()?;
            order::id(self.source, previous, id)?;
            previous = Some(id);
            (self.emit)(JoinEvent {
                domain,
                id,
                kind: JoinKind::DeclaredId,
            })?;
            count = count.checked_add(1).ok_or(ValidationIssue::Overflow)?;
        }
        self.token()?;
        if count == 0 {
            self.facts.producer_tokens = false;
        }
        Ok(())
    }
}
