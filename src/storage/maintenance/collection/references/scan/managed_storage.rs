mod generation;
mod runs;

use super::{bound::DirectoryObservation, ArtifactReferences, Inputs, ReferenceIssue};
use crate::storage::locks::FixedControlScratch;
use std::path::Path;

pub(super) fn scan(
    storage: &Path,
    scratch: &mut FixedControlScratch,
    inputs: &mut Inputs<'_, '_>,
    result: &mut ArtifactReferences,
) -> Result<(), ReferenceIssue> {
    let generations_source = DirectoryObservation::new(storage.join("generations"), scratch)?;
    let runs_source = DirectoryObservation::new(storage.join("runs"), scratch)?;
    let generations = generations_source.anchor(scratch)?;
    let runs = runs_source.anchor(scratch)?;
    let mut buffer = [0; 4096];
    generation::observe_all(&generations, &mut buffer, inputs, result)?;
    runs::observe(&runs, &mut buffer, inputs.cancel, result)?;
    generations_source.recheck(scratch)?;
    runs_source.recheck(scratch)
}
