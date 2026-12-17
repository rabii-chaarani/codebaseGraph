use crate::protocol::{MaintenanceSummary, NativeSyntaxMaterializationResponse};
use crate::storage::managed::ManagedJanitorReport;
use std::path::Path;

mod plan;
pub(crate) use plan::plan_materialization_payload;
mod janitor;
pub(super) use janitor::record_managed_janitor_report;
/// The former manifest-only deletion loop had no destination/use ownership
/// proof and could scan without a budget. Leave the owned collector's work
/// pending rather than exercising authorityless ArtifactStore::delete_key.
pub(super) fn defer_artifact_maintenance(response: &mut NativeSyntaxMaterializationResponse) {
    let summary = response
        .maintenance
        .get_or_insert_with(MaintenanceSummary::default);
    summary.pending = true;
    let reason = "artifact_collection_requires_owned_maintenance";
    if !summary.reasons.iter().any(|value| value == reason) {
        summary.reasons.push(reason.into());
    }
}

pub(super) fn record_postpublication_cleanup_error(
    response: &mut NativeSyntaxMaterializationResponse,
    reason: &str,
    error: String,
) {
    let summary = response
        .maintenance
        .get_or_insert_with(MaintenanceSummary::default);
    summary.pending = true;
    summary.reasons.push(reason.into());
    summary.errors.push(error.clone());
    response
        .diagnostics
        .push(format!("cleanup pending: {error}"));
}

pub(super) fn append_managed_janitor_secondary(
    primary_error: String,
    report: &mut ManagedJanitorReport,
) -> String {
    append_cleanup_error(
        primary_error,
        report
            .first_issue
            .take()
            .map(|issue| issue.source.to_string()),
    )
}

pub(super) fn append_cleanup_error(primary_error: String, cleanup_error: Option<String>) -> String {
    match cleanup_error {
        Some(cleanup_error) if !cleanup_error.is_empty() => {
            format!("{primary_error}; cleanup failed: {cleanup_error}")
        }
        _ => primary_error,
    }
}

pub(super) fn append_cleanup_errors(primary_error: String, cleanup_errors: Vec<String>) -> String {
    if cleanup_errors.is_empty() {
        primary_error
    } else {
        format!(
            "{primary_error}; cleanup failed: {}",
            cleanup_errors.join("; ")
        )
    }
}

#[cfg(test)]
mod tests;
