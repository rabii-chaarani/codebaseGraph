use crate::storage::locks::{FixedControlError, FixedFileStamp, RootedDirectory};

use super::super::super::names::NAMES;
use super::Intent;

mod directories;
mod files;
mod required;

type Observations = ([Option<FixedFileStamp>; 16], u16);

pub(super) fn observe(
    root: &RootedDirectory,
    intent: &mut Intent,
    bytes: &mut [u8; 4096],
) -> Result<Observations, FixedControlError> {
    let mut stamps = [None; 16];
    let mut present = 0;
    for (index, name) in NAMES.into_iter().enumerate() {
        let exists = if index >= 13 {
            directories::observe(root, intent, bytes, index, name)?
        } else {
            stamps[index] = files::observe(root, intent, index, name)?;
            stamps[index].is_some()
        };
        if exists {
            present |= 1 << index;
        }
    }
    required::check(intent)?;
    Ok((stamps, present))
}
