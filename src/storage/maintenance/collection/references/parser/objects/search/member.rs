use super::{Parser, ReferenceIssue};
use crate::storage::maintenance::collection::references::parser::objects::fields::Field;

impl Parser<'_> {
    pub(super) fn search_member(&mut self, field: Field) -> Result<(), ReferenceIssue> {
        match field.index {
            Some(0) => self.string(field.value),
            Some(2) => self.strings(field.value, true),
            Some(_) => self.unsigned(field.value),
            None => self.skip(field.value),
        }
    }
}
