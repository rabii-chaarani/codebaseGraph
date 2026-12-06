use crate::error::NativeError;
use crate::storage::locks::{FixedControlError as Error, FixedControlProblem as Problem};

pub(super) fn native(error: NativeError) -> Error {
    match error {
        NativeError::Io(e) => e.into(),
        _ => Error::Invalid(Problem::Changed),
    }
}
