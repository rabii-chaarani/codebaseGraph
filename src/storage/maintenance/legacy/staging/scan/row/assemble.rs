use super::super::super::{StagingIssue, StagingRowWitness};
use super::super::Scanner;
use super::schema::for_kind;
use crate::storage::maintenance::collection::json::TokenKind;

impl Scanner<'_> {
    pub(in crate::storage::maintenance::legacy::staging) fn row(
        &mut self,
        mut row: StagingRowWitness,
    ) -> Result<StagingRowWitness, StagingIssue> {
        let schema = for_kind(row.profile.kind);
        let mut seen = 0;
        loop {
            let token = self.token()?;
            if token.kind == TokenKind::ObjectEnd {
                break;
            }
            self.row_field(schema, token, &mut row, &mut seen)?;
        }
        if seen & schema.required != schema.required {
            return Err(StagingIssue::Unknown);
        }
        self.verify_row(&row)?;
        Ok(row)
    }
}
