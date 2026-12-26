use crate::storage::locks::{FixedControlError, FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::collection::budget::ReservedBytes;

use super::intent::Intent;
use super::site::Site;

mod children;
mod digest;
mod visit;

pub(super) struct ObservedRoot {
    pub(super) directory: Option<RootedDirectory>,
    pub(super) stamps: [Option<FixedFileStamp>; 16],
    pub(super) present: u16,
}

pub(super) fn observe(
    site: &Site<'_>,
    intent: &mut Intent,
    visit: &mut ReservedBytes,
) -> Result<ObservedRoot, FixedControlError> {
    let directory = site.open_root(intent.spec.root, intent.terminal.is_some())?;
    let (stamps, present) = if let Some(directory) = &directory {
        let bytes = visit::known(directory, visit)?;
        children::observe(directory, intent, bytes)?
    } else {
        ([None; 16], 0)
    };
    Ok(ObservedRoot {
        directory,
        stamps,
        present,
    })
}
