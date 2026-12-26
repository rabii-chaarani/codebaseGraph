use super::super::files::stable::stamp;
use crate::error::NativeError;
use serde::Deserialize;
use std::fs::File;
use std::io::Read;
use {
    crate::storage::locks::FileIdentity, crate::storage::locks::FixedFileStamp,
    crate::storage::locks::RootedDirectory,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Cohort {
    version: u32,
    root: CohortIdentity,
    coordination: CohortIdentity,
    coordination_incarnation: [u8; 32],
    #[serde(rename = "origin")]
    _origin: CohortOrigin,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CohortIdentity {
    volume: u64,
    index: u64,
}

impl CohortIdentity {
    fn physical(&self) -> FileIdentity {
        FileIdentity::from_fixed_words(self.volume, self.index)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum CohortOrigin {
    GuardedCreation,
    ControlledMigration,
}

pub(super) fn open(
    root: &RootedDirectory,
    coordination: FileIdentity,
    incarnation: [u8; 32],
) -> Result<Option<(File, FixedFileStamp)>, NativeError> {
    let file = root.open_readonly_file(b".use-cohort.json")?;
    let before = stamp(&file)?;
    let mut bytes = [0; 1024];
    if before.len() > bytes.len() as u64 {
        return Ok(None);
    }
    let image = &mut bytes[..before.len() as usize];
    (&file).read_exact(image)?;
    let Ok(record) = serde_json::from_slice::<Cohort>(image) else {
        return Ok(None);
    };
    let matches = record.version == 2
        && record.root.physical() == root.identity()
        && record.coordination.physical() == coordination
        && record.coordination_incarnation == incarnation;
    Ok(matches.then_some((file, before)))
}
