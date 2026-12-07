use super::CandidateError;

pub(in crate::storage::maintenance::collection::candidate) fn io(
    error: std::io::Error,
) -> CandidateError {
    #[cfg(test)]
    if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
        eprintln!("cleanup candidate filesystem error: {error:?}");
    }
    CandidateError::Io(error.kind())
}
pub(in crate::storage::maintenance::collection::candidate) fn evidence(
    error: crate::error::NativeError,
) -> CandidateError {
    match error {
        crate::error::NativeError::Io(error) => io(error),
        crate::error::NativeError::SourceChanged { .. } => CandidateError::Stale,
        _ => CandidateError::InvalidEvidence,
    }
}
pub(in crate::storage::maintenance::collection::candidate) fn absent(
    error: &std::io::Error,
) -> bool {
    error.kind() == std::io::ErrorKind::NotFound
}
