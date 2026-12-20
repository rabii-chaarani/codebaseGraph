use std::fs;
use std::path::Path;

use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind, FixedControlScratch,
};
use crate::storage::maintenance::collection::budget::MutationGrant;

pub(in crate::storage::maintenance::lifecycle::ownership) mod persist;

pub(in crate::storage::maintenance::lifecycle::ownership) fn fixed_epoch_open(
    path: &Path,
    kind: FixedControlKind,
    write: bool,
    scratch: &mut FixedControlScratch,
    grant: &mut MutationGrant,
) -> Result<fs::File, FixedControlError> {
    grant.take_entry()?;
    let file = open_fixed_control(path, kind, write, scratch)?;
    grant.check_time()?;
    Ok(file)
}

pub(in crate::storage::maintenance::lifecycle::ownership) mod current;
pub(in crate::storage::maintenance::lifecycle::ownership) mod grant;
