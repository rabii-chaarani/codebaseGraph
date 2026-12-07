use super::super::super::super::{file_stamp, staging_profile, Span};
use super::super::{CleanupMemory, RootedDirectory, StagingIssue, StagingRowWitness};
use super::budget;
use super::Draft;

impl Draft {
    pub(in crate::storage::maintenance::legacy::staging::scan::validate) fn open(
        parent: &RootedDirectory,
        name: &[u8],
        memory: &CleanupMemory,
    ) -> Result<Self, StagingIssue> {
        let profile = staging_profile(name).ok_or(StagingIssue::Unknown)?;
        let floor = budget::reserve(memory)?;
        let file = parent.open_readonly_file(name)?;
        let stamp = file_stamp(&file)?;
        let mut address = [0; 255];
        address[..name.len()].copy_from_slice(name);
        let row = StagingRowWitness {
            profile,
            parent: parent.identity(),
            name: address,
            name_len: name.len() as u8,
            stamp,
            ordinal: 0,
            fields: [Span::default(); 8],
        };
        Ok(Self {
            row,
            file,
            _floor: floor,
        })
    }
}
