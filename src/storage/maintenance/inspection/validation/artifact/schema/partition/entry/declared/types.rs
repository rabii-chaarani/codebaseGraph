use super::super::super::Scanner;
use crate::storage::maintenance::inspection::validation::{
    ByteSource, JoinEvent, JoinKind, TokenKind, ValidationIssue,
};

use super::order;

impl<S: ByteSource + ?Sized> Scanner<'_, S> {
    pub(in crate::storage::maintenance::inspection::validation::artifact) fn types(
        &mut self,
        domain: u64,
    ) -> Result<(), ValidationIssue> {
        self.expect(TokenKind::ObjectStart)?;
        let mut previous = None;
        let mut count = 0u64;
        while self.peek()?.kind != TokenKind::ObjectEnd {
            let id = self.key()?;
            order::kind(self.source, previous, id)?;
            previous = Some(id);
            let kind = self.string()?;
            (self.emit)(JoinEvent {
                domain,
                id,
                kind: JoinKind::DeclaredType { kind },
            })?;
            count += 1;
        }
        self.token()?;
        if count == 0 {
            self.facts.producer_tokens = false;
        }
        Ok(())
    }
}
