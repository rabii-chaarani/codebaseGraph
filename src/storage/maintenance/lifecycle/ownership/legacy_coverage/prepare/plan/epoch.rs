use super::super::Problem;
use super::{Error, ReferenceDomain, Step};
use crate::storage::locks::{FixedControlKind as Kind, FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::lifecycle::ownership;
use {
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::errors::native,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::names::NAMES,
};

pub(super) fn done(domain: &ReferenceDomain, root: &RootedDirectory) -> Result<Step, Error> {
    let file = root.open_readonly_file(NAMES[19])?;
    let epoch = ownership::read_reference_epoch(&domain.artifact_root).map_err(native)?;
    if !epoch.record.covered
        || epoch.record.scope != domain.scope
        || !ownership::epoch_root_matches(&domain.artifact_root, &epoch.record, None)
            .map_err(native)?
    {
        return Err(Problem::Changed.into());
    }
    Ok(Step::Done(FixedFileStamp::capture(&file, Kind::File)?))
}
