mod visit;

use super::{ArtifactReferences, Inputs, ReferenceIssue};
use crate::storage::locks::RootedDirectory;

pub(super) fn observe_all(
    generations: &RootedDirectory,
    bytes: &mut [u8; 4096],
    inputs: &mut Inputs<'_, '_>,
    result: &mut ArtifactReferences,
) -> Result<(), ReferenceIssue> {
    let mut failure = None;
    generations
        .visit_entries(bytes, &mut |name| {
            let observed = if (inputs.cancel)() {
                Err(ReferenceIssue::Cancelled)
            } else {
                visit::observe_one(generations, name, inputs)
            };
            visit::accumulate(observed, result, &mut failure)
        })
        .map_err(|error| failure.unwrap_or_else(|| error.into()))
}
