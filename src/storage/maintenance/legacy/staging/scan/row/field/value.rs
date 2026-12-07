use super::super::schema::Field;
use super::{JsonToken, Scanner, StagingIssue, StagingRowWitness};
use crate::storage::maintenance::collection::json::TokenKind;

impl Scanner<'_> {
    pub(super) fn apply_field(
        &mut self,
        field: &Field,
        token: JsonToken,
        row: &mut StagingRowWitness,
    ) -> Result<(), StagingIssue> {
        match *field {
            Field::Metadata => row.fields[4] = self.metadata(token)?,
            Field::Number(_, true) if token.kind == TokenKind::Null => {}
            Field::Number(kind, _) => self.number(token, kind)?,
            Field::Text(witness) => {
                let span = self.string(token)?;
                if let Some(index) = witness {
                    row.fields[index] = span;
                }
            }
        }
        Ok(())
    }
}
