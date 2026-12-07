use std::fs::File;

use crate::storage::locks::{FileIdentity, FixedControlError, RootedDirectory};
use crate::storage::maintenance::lifecycle::controls::PublisherBinding;

use super::super::super::super::errors::fixed_invalid;
use super::super::super::binding;
use super::super::super::names::BINDING;

pub(super) fn read(
    root: &RootedDirectory,
    scope: (FileIdentity, FileIdentity, [u8; 32], FileIdentity),
    startup: FileIdentity,
) -> Result<(File, PublisherBinding), FixedControlError> {
    let binding_file = root.open_readonly_file(BINDING)?;
    let binding = binding::decode(&binding_file)?;
    if (binding.root, binding.coordination, binding.incarnation) != (scope.0, scope.1, scope.2)
        || binding.stream != Some(startup)
    {
        return Err(fixed_invalid());
    }

    Ok((binding_file, binding))
}
