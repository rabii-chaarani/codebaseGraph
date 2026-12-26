use super::super::super::{recheck, Source, StagingIssue, StagingPayloadCertificate};
use crate::storage::locks::RootedDirectory;
use std::fs::File;

pub(super) fn open_verified(
    root: &RootedDirectory,
    certificate: &StagingPayloadCertificate,
    cancel: &dyn Fn() -> bool,
) -> Result<File, StagingIssue> {
    let row = &certificate.row;
    let name = &row.name[..usize::from(row.name_len)];
    let file = root.open_readonly_file(name)?;
    recheck(row.stamp, &file)?;
    let source = Source {
        file: &file,
        len: row.stamp.len(),
    };
    if super::super::super::source_digest::payload(&source, cancel)? != certificate.digest {
        return Err(StagingIssue::Changed);
    }
    recheck(row.stamp, &file)?;
    recheck(row.stamp, &root.open_readonly_file(name)?)?;
    Ok(file)
}
