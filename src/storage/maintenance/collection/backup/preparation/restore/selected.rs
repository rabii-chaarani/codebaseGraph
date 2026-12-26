use crate::storage::maintenance::collection::backup::{
    changed, FixedControlError, RootedDirectory,
};

use super::bound::Bound;
use std::io;

pub(super) fn open(bound: &Bound) -> Result<Option<RootedDirectory>, FixedControlError> {
    let control = &bound.control;
    let source = match bound.shard.open_directory_readonly(bound.address.name()) {
        Ok(source) => source,
        Err(error)
            if error.kind() == io::ErrorKind::NotFound
                && control.record.stage == 4
                && control.source_receipt.is_some() =>
        {
            return Ok(None)
        }
        Err(error) => return Err(error.into()),
    };
    if source.identity() != control.record.source {
        return Err(changed());
    }
    Ok(Some(source))
}
