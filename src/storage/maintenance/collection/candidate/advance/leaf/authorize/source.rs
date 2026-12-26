mod opened;

use super::super::super::super::encode_key;
use crate::storage::locks::FixedControlError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::advance::leaf::error::invalid;
use crate::storage::maintenance::collection::journal::RetirementLeaf;

pub(in crate::storage::maintenance::collection::candidate::advance::leaf) use opened::Opened;

pub(super) fn open(
    root: &RootedDirectory,
    leaf: &RetirementLeaf,
    grant: &mut MutationGrant,
) -> Result<Opened, FixedControlError> {
    let key = encode_key(&leaf.key);
    grant.check_time()?;
    let prefix = if leaf.source_kind == 0 {
        Some(root.open_directory(&key[..2])?)
    } else {
        None
    };
    let parent = prefix.as_ref().unwrap_or(root);
    let name = if leaf.source_kind == 0 {
        key.as_slice()
    } else {
        leaf.source_name.as_slice()
    };
    grant.check_time()?;
    let directory = parent.open_directory(name)?;
    if directory.identity() != leaf.directory {
        return Err(invalid());
    }
    Ok(Opened {
        key,
        prefix,
        directory,
    })
}
