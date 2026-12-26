use super::{Parser, ReferenceIssue, TokenKind};
use crate::storage::maintenance::collection::references::parser::objects::fields::Field;

impl Parser<'_> {
    pub(super) fn manifest_member(&mut self, field: Field) -> Result<(), ReferenceIssue> {
        match field.index {
            Some(0) => self.unsigned(field.value),
            Some(1 | 2) => self.string(field.value),
            Some(3) if field.value.kind == TokenKind::Null => Ok(()),
            Some(3) => self.string(field.value),
            Some(4) => self.search(field.value),
            Some(5) => self.files(field.value),
            Some(_) => unreachable!(),
            None => self.skip(field.value),
        }
    }
}
