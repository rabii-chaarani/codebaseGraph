mod result;

pub(super) use self::result::accumulate;

use super::{Inputs, ReferenceIssue, RootedDirectory};
use crate::storage::maintenance::collection::references::scan::bound::ManifestObservation;

pub(super) fn observe_one(
    generations: &RootedDirectory,
    name: &[u8],
    inputs: &mut Inputs<'_, '_>,
) -> Result<bool, ReferenceIssue> {
    // An unrecognized leaf makes the generation scan incomplete.
    if !name.starts_with(b"gen-") {
        return Err(ReferenceIssue::Unknown);
    }
    let generation = generations.open_directory_readonly(name)?;
    let manifest = ManifestObservation::new(generation.open_readonly_file(b"manifest.json")?)?;
    let hit = inputs.read_manifest(&manifest.file)?;
    let current = generation.open_readonly_file(b"manifest.json")?;
    manifest.recheck(&current)?;
    if generations.open_directory_readonly(name)?.identity() != generation.identity() {
        return Err(ReferenceIssue::Stale);
    }
    Ok(hit)
}
