use {
    crate::storage::maintenance::collection::candidate::candidate_reason,
    crate::storage::maintenance::collection::candidate::CandidateReport,
};

pub(super) fn record(reasons: &mut Vec<String>, report: &CandidateReport) {
    for bit in 0..64 {
        if report.reasons & (1u64 << bit) != 0 {
            if let Some(reason) = candidate_reason(bit) {
                reasons.push(reason.into());
            }
        }
    }
    if report.deferred {
        reasons.push("maintenance_candidate_deferred".into());
    }
    if report.unknown {
        reasons.push("maintenance_candidate_unknown".into());
    }
}
