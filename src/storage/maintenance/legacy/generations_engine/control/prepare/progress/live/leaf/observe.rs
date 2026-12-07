use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance::legacy::generations_engine::{leaf_name, optional_file, Job};
use std::fs::File;

pub(super) struct ObservedLeaf {
    _member: RootedDirectory,
    pub(super) name: Vec<u8>,
    pub(super) file: Option<File>,
}

pub(super) fn leaf(job: &Job, index: u16) -> Result<ObservedLeaf, FixedControlError> {
    let member =
        RootedDirectory::open_readonly_root(&job.member, job.closed_version().member_identity())?;
    let name = leaf_name(job, index)?;
    let file = optional_file(&member, &name)?;
    Ok(ObservedLeaf {
        _member: member,
        name,
        file,
    })
}
