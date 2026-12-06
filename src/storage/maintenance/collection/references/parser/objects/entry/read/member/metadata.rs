use super::{Parser, ReferenceIssue};
use crate::storage::maintenance::collection::json::JsonToken;

impl Parser<'_> {
    pub(super) fn entry_metadata(
        &mut self,
        index: usize,
        value: JsonToken,
    ) -> Result<(), ReferenceIssue> {
        match index {
            11 => self.string(value),
            5 | 6 => self.strings(value, false),
            7 | 8 => self.strings(value, true),
            9 | 10 => self.unsigned(value),
            _ => unreachable!(),
        }
    }
}
