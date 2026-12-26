use std::path::Path;

use crate::storage::locks::{
    FileIdentity, FixedControlError, FixedControlScratch, FixedFileStamp, RootedDirectory,
};
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::{selector, verify, ParentControls};

pub(in crate::storage::maintenance::lifecycle::workspace_gate) fn open(
    path: &Path,
    root_identity: FileIdentity,
    stamps: &[FixedFileStamp; 4],
    scratch: &mut FixedControlScratch,
    grant: &mut MutationGrant,
) -> Result<ParentControls, FixedControlError> {
    grant.take_entry()?;
    let root = RootedDirectory::open_fixed(path, root_identity, true, scratch)?;

    let selector = selector::lock(&root, &stamps[1], grant)?;
    verify::unchanged(&root, stamps, grant)?;
    Ok(ParentControls { root, selector })
}
