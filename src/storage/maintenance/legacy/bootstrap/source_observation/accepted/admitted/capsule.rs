use super::{boxed, Accepted, Controls};
use crate::storage::locks::{
    created_file_nonce, FixedControlError, FixedControlProblem as Problem,
};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::read_creation_capsule,
};

pub(super) fn recover(
    controls: &Controls<'_>,
    observation_error: FixedControlError,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<Accepted>>, FixedControlError> {
    if let Some(capsule) = read_creation_capsule(&controls.root, &controls.state)? {
        if created_file_nonce(&controls.state)? == Some(capsule.permission.job) {
            return boxed((capsule.template, capsule.permission), memory);
        }
    }
    match observation_error {
        FixedControlError::Invalid(Problem::Busy) => Err(invalid(Problem::Busy)),
        _ => Ok(None),
    }
}
