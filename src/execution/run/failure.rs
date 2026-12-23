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

pub(super) fn scan(error: NativeError) -> Failure {
    Failure(error, Some("scan"))
}

pub(super) fn database(error: NativeError) -> Failure {
    Failure(error, Some("database"))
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

#[test]
fn publication_labels_parent_io_without_changing_native_errors() {
    for (phase, wrap) in [
        ("scan", scan as fn(NativeError) -> Failure),
        ("database", database),
    ] {
        let failure = || wrap(NativeError::Io(std::io::Error::from_raw_os_error(28)));
        let native = failure().0;
        assert!(matches!(&native, NativeError::Io(e) if e.raw_os_error() == Some(28)));
        let source = NativeError::SourceChanged {
            path: "unit.rs".into(),
        };
        let original = source.to_string();
        assert_eq!(terminal(wrap(source)), original);
        assert!(terminal(failure()).ends_with(&format!("(phase={phase})")));
    }
}

#[cfg(test)]
mod tests;
