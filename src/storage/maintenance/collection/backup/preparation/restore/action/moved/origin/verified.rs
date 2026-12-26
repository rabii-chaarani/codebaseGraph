use crate::storage::maintenance::collection::backup::{
    only_origin, BackupRestoreRecord, FixedControlError, FixedControlKind, FixedFileStamp,
    RootedDirectory,
};

use super::matches;
use crate::storage::maintenance::lifecycle::origin::{OriginFacts, ORIGIN_NAME};

pub(super) fn capture(
    facts: &OriginFacts,
    source: &RootedDirectory,
    record: BackupRestoreRecord,
) -> Result<Option<FixedFileStamp>, FixedControlError> {
    let mut scratch = [0; 4096];
    if !matches::receipt(facts, source, record) || !only_origin(source, &mut scratch)? {
        return Ok(None);
    }
    let receipt = source.open_readonly_file(ORIGIN_NAME)?;
    let stamp = FixedFileStamp::capture(&receipt, FixedControlKind::File)?;
    Ok((stamp.identity() == facts.receipt).then_some(stamp))
}
