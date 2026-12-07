use crate::error::NativeError;

pub(crate) fn invalid(reason: &str) -> NativeError {
    NativeError::InvalidInput(reason.into())
}
