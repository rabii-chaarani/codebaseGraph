use crate::error::NativeError;
use crate::storage::locks::{FixedControlError, FixedControlProblem};

pub(super) fn invalid() -> NativeError {
    NativeError::InvalidInput("workspace_removal_unverified".into())
}
#[track_caller]
pub(super) fn fixed_invalid() -> FixedControlError {
    #[cfg(test)]
    if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
        eprintln!(
            "workspace removal rejected at {}",
            std::panic::Location::caller()
        );
    }
    FixedControlError::Invalid(FixedControlProblem::InvalidRecord)
}
pub(super) fn fixed_native(error: NativeError) -> FixedControlError {
    match error {
        NativeError::Io(error) => error.into(),
        _ => fixed_invalid(),
    }
}
