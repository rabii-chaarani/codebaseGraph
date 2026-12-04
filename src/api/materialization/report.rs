use crate::protocol::{MaintenanceSummary, NativeSyntaxMaterializationResponse};
use crate::storage::managed::ManagedJanitorReport;
use std::path::Path;

pub(crate) fn plan_materialization_payload(
    response: &NativeSyntaxMaterializationResponse,
    mode: &str,
    manifest_path: &Path,
) -> serde_json::Value {
    let rebuilt_paths = response.diff.rebuild_paths();
    let skipped_paths = response
        .snapshots
        .iter()
        .filter(|(_, snapshot)| snapshot.language.is_none())
        .map(|(path, _)| path.clone())
        .collect::<Vec<_>>();
    let ignored_paths = response
        .diagnostics
        .iter()
        .filter_map(|diagnostic| diagnostic.strip_prefix("Ignored file: "))
        .map(str::to_string)
        .collect::<Vec<_>>();
    serde_json::json!({
        "mode": mode,
        "scanned": response.snapshots.len(),
        "rebuilt": rebuilt_paths.len(),
        "skipped": skipped_paths.len(),
        "ignored": ignored_paths.len(),
        "deleted": response.diff.deleted.len(),
        "diagnostics": response.diagnostics,
        "manifest_path": manifest_path,
        "rebuilt_paths": rebuilt_paths,
        "skipped_paths": skipped_paths.clone(),
        "ignored_paths": ignored_paths,
        "deleted_paths": response.diff.deleted.clone(),
        "would_rebuild": response.diff.rebuild_paths(),
        "would_delete": response.diff.deleted,
        "would_skip": skipped_paths,
        "graph_summary": response.graph_summary,
        "node_rows": response.node_rows,
        "edge_rows": response.edge_rows,
        "connector_rows": response.connector_rows,
        "database_written": response.database_written,
        "progress_events": response.progress_events,
        "phase_timings": response.phase_timings,
    })
}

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

pub(super) fn record_managed_janitor_report(
    response: &mut NativeSyntaxMaterializationResponse,
    mut report: ManagedJanitorReport,
) {
    let summary = response
        .maintenance
        .get_or_insert_with(MaintenanceSummary::default);
    if !report.observation_complete {
        summary.observation_complete = false;
        summary
            .reasons
            .push("managed_janitor_observation_incomplete".into());
    }
    if let Some(reason) = report.deferred_reason {
        if !report.observation_complete {
            summary.reasons.push(reason.into());
        }
    }
    summary.pending |= report.pending;
    if let Some(issue) = report.first_issue.take() {
        let reason = if report.pending {
            issue.stage.reason()
        } else {
            "managed_janitor_issue_resolved"
        };
        summary.reasons.push(reason.into());
        let error = issue.source.to_string();
        summary.errors.push(error.clone());
        response.diagnostics.push(format!(
            "{}: {error}",
            if report.pending {
                "cleanup pending"
            } else {
                "cleanup diagnostic"
            }
        ));
    }
    if report.issue_count > 1 {
        summary
            .reasons
            .push("additional_managed_janitor_errors_omitted".into());
        response.diagnostics.push(format!(
            "{} additional managed cleanup errors",
            report.issue_count - 1
        ));
    }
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
