use crate::storage::maintenance::inspection::validation::{
    RawRowsMatch, ReplayEvents, ValidationIssue,
};

use super::{Input, Table};

pub(super) fn aggregate<S: ReplayEvents + ?Sized>(
    input: &Input<'_, S>,
    table: &mut Table,
    prefix: &[u8; 32],
    stats: &mut RawRowsMatch,
) -> Result<(), ValidationIssue> {
    input.replay(stats, |event| {
        let hash = input.hash(event)?;
        if &hash == prefix {
            if let Ok(index) = table.find(input.source, event, hash)? {
                table.apply(index, event, hash)?;
            }
        }
        Ok(())
    })
}
