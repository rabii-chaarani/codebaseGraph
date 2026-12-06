use super::{ArtifactReferences, FixedControlScratch, Inputs, ReferenceIssue};
use std::{fs::File, path::Path};
use {
    crate::storage::locks::open_fixed_control, crate::storage::locks::FixedControlKind,
    crate::storage::maintenance::collection::references::scan::bound::ManifestObservation,
    crate::storage::maintenance::collection::references::scan::control,
};

pub(super) fn scan(
    path: &Path,
    scratch: &mut FixedControlScratch,
    inputs: &mut Inputs<'_, '_>,
    result: &mut ArtifactReferences,
) -> Result<(), ReferenceIssue> {
    let manifest = ManifestObservation::new(open_manifest(path, scratch)?)?;
    match crate::storage::maintenance::collection::references::manifest_reference_context(
        &manifest.file,
        inputs.key,
        inputs.memory,
        inputs.cancel,
    ) {
        Ok(context) => {
            if let Some(context) = context {
                (inputs.visit)(&manifest.file, context)?;
            }
            result.referenced = context.is_some();
        }
        Err(ReferenceIssue::Unknown) => result.complete = false,
        Err(error) => return Err(error),
    }
    let current = open_manifest(path, scratch)?;
    manifest.recheck(&current)
}

fn open_manifest(path: &Path, scratch: &mut FixedControlScratch) -> Result<File, ReferenceIssue> {
    open_fixed_control(path, FixedControlKind::File, false, scratch).map_err(control)
}
