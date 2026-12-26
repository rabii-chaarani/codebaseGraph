use crate::{
    error::NativeError,
    storage::locks::{FixedControlError, FixedControlProblem},
};

pub(super) fn changed() -> FixedControlError {
    FixedControlProblem::Changed.into()
}

pub(super) fn native(error: NativeError) -> FixedControlError {
    match error {
        NativeError::Io(error) => error.into(),
        _ => changed(),
    }
}
