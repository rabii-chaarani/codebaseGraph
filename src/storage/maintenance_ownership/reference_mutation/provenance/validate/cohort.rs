use std::fs::File;
use std::path::PathBuf;

use crate::error::NativeError;

use super::super::super::super::ArtifactCohortRecord;
use super::ArtifactRootProducerCapability;

mod image;
mod open;
mod stable;

pub(super) struct Cohort {
    path: PathBuf,
    file: File,
    record: ArtifactCohortRecord,
    length: u64,
}

pub(super) fn capture(
    owner: &ArtifactRootProducerCapability<'_>,
) -> Result<Option<Cohort>, NativeError> {
    let path = owner.root.join(".use-cohort.json");
    let Some(file) = open::identified(&path, owner.binding.cohort)? else {
        return Ok(None);
    };
    let Some((record, length)) = image::read(&file)? else {
        return Ok(None);
    };
    Ok(Some(Cohort {
        path,
        file,
        record,
        length,
    }))
}
