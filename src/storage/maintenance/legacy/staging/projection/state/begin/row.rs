use super::super::super::super::{file_stamp, staging_profile, StagingRowWitness};
use super::{RootedDirectory, Span, StagingIssue};
use std::fs::File;

pub(super) fn capture(
    root: &RootedDirectory,
    name: &[u8],
) -> Result<(StagingRowWitness, File), StagingIssue> {
    let profile = staging_profile(name).ok_or(StagingIssue::Unknown)?;
    let file = root.open_readonly_file(name)?;
    let stamp = file_stamp(&file)?;
    let mut copy = [0; 255];
    copy[..name.len()].copy_from_slice(name);
    let row = StagingRowWitness {
        profile,
        parent: root.identity(),
        name: copy,
        name_len: name.len() as u8,
        stamp,
        ordinal: 0,
        fields: [Span::default(); 8],
    };
    Ok((row, file))
}
