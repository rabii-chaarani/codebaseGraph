mod value;

use super::super::super::{StagingIssue, StagingRowWitness};
use super::super::Scanner;
use super::schema::Schema;
use crate::storage::maintenance::collection::json::JsonToken;

impl Scanner<'_> {
    pub(super) fn row_field(
        &mut self,
        schema: &Schema,
        token: JsonToken,
        row: &mut StagingRowWitness,
        seen: &mut u32,
    ) -> Result<(), StagingIssue> {
        let mut name = [0; 32];
        let len = self.field_name(token, &mut name)?;
        let index = schema
            .fields
            .iter()
            .position(|field| field.0 == &name[..len])
            .ok_or(StagingIssue::Unknown)?;
        let bit = 1u32 << index;
        if *seen & bit != 0 {
            return Err(StagingIssue::Unknown);
        }
        *seen |= bit;
        let value = self.token()?;
        self.apply_field(&schema.fields[index].1, value, row)
    }
}
