use super::super::{invalid, staging, FixedControlError};

pub(in crate::storage::maintenance::legacy::engine::staging_job) fn staging_error(
    error: staging::StagingIssue,
) -> FixedControlError {
    #[cfg(test)]
    if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
        eprintln!("legacy staging validation rejected: {error:?}");
    }
    match error {
        staging::StagingIssue::Resource(e) => FixedControlError::Resource(e),
        staging::StagingIssue::Io(kind) => FixedControlError::Io(std::io::Error::from(kind)),
        _ => invalid(),
    }
}
pub(in crate::storage::maintenance::legacy::engine::staging_job) fn staging_trace(
    operation: &str,
    error: FixedControlError,
) -> FixedControlError {
    #[cfg(test)]
    if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
        eprintln!("legacy staging {operation}: {error:?}");
    }
    let _ = operation;
    error
}
