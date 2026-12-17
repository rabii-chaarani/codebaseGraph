use super::*;
pub(in crate::api::materialization) fn record_managed_janitor_report(
    response: &mut NativeSyntaxMaterializationResponse,
    mut report: ManagedJanitorReport,
) {
    let summary = response
        .maintenance
        .get_or_insert_with(MaintenanceSummary::default);
    observe(summary, &report);
    record_issue(summary, &mut response.diagnostics, &mut report);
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
fn observe(summary: &mut MaintenanceSummary, report: &ManagedJanitorReport) {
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
}
fn record_issue(
    summary: &mut MaintenanceSummary,
    diagnostics: &mut Vec<String>,
    report: &mut ManagedJanitorReport,
) {
    if let Some(issue) = report.first_issue.take() {
        let reason = if report.pending {
            issue.stage.reason()
        } else {
            "managed_janitor_issue_resolved"
        };
        summary.reasons.push(reason.into());
        let error = issue.source.to_string();
        summary.errors.push(error.clone());
        diagnostics.push(format!(
            "{}: {error}",
            if report.pending {
                "cleanup pending"
            } else {
                "cleanup diagnostic"
            }
        ));
    }
}
