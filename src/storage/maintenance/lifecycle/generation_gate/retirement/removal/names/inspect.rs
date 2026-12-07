use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::budget::MutationGrant;

use crate::storage::maintenance::lifecycle::generation_gate::retirement::removal::names::ControlledNames;
use crate::storage::maintenance::lifecycle::generation_gate::scratch::RemovalScratch;

mod entry;

pub(in crate::storage::maintenance::lifecycle::generation_gate::retirement::removal) fn inspect(
    directory: &RootedDirectory,
    scratch: &mut RemovalScratch,
    names: &ControlledNames<'_>,
    grant: &mut MutationGrant,
) -> Result<[bool; 7], NativeError> {
    let mut seen = [false; 7];
    directory.visit_entries(&mut scratch.names, &mut |name| {
        seen[entry::verify(directory, names, name, grant)?] = true;
        Ok(())
    })?;
    if scratch.initial_is_idle()
        && seen
            .iter()
            .zip(names)
            .any(|(seen, (_, id))| id.is_some() && !seen)
    {
        return Err(NativeError::InvalidInput(
            "generation_removal_control_missing".into(),
        ));
    }
    Ok(seen)
}
