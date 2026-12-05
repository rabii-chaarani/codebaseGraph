use crate::storage::inventory::measurement::Measurement;

pub(super) fn record(reasons: &mut Vec<String>, measurement: &Measurement) {
    if !measurement.complete {
        reasons.push("maintenance_measurement_partial_lower_bounds".into());
    }
    if !measurement.references_complete {
        reasons.push("active_cache_references_incomplete".into());
    }
    if measurement.resource_limited {
        reasons.push("maintenance_measurement_resource_limit".into());
    }
    if measurement.allocation_unknown {
        reasons.push("allocated_bytes_unavailable".into());
    }
    if measurement.unknown_entries {
        reasons.push("unknown_entries_retained".into());
    }
}
