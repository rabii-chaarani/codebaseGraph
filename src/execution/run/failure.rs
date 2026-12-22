use super::NativeError;

/// Keep native errors intact for library callers. Only the publication
/// adapter renders the phase alongside an otherwise unlabelled I/O error.
#[derive(Debug)]
pub(super) struct Failure(pub(super) NativeError, Option<&'static str>);

impl From<NativeError> for Failure {
    fn from(error: NativeError) -> Self {
        Self(error, None)
    }
}

pub(super) fn staging(error: NativeError) -> Failure {
    Failure(error, Some("staging"))
}

pub(super) fn search(error: NativeError) -> Failure {
    Failure(error, Some("search"))
}

pub(super) fn terminal(failure: Failure) -> String {
    match failure {
        Failure(NativeError::Io(error), Some(phase)) => format!("{error} (phase={phase})"),
        Failure(error, _) => error.to_string(),
    }
}

#[cfg(test)]
mod tests;
