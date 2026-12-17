use super::*;

pub(super) fn apply(
    response: &mut NativeSyntaxMaterializationResponse,
    metrics: metrics::Metrics,
    parse_bytes: u64,
) {
    response.search_backend = metrics.backend;
    response.spill_bytes = response.spill_bytes.saturating_add(metrics.spill);
    response
        .phase_high_water_marks
        .insert("parse".to_string(), parse_bytes);
    if let Some(high_water_bytes) = metrics.search {
        response
            .phase_high_water_marks
            .insert("search_index".to_string(), high_water_bytes);
    }
    if metrics.database > 0 {
        response
            .phase_high_water_marks
            .insert("database_write".to_string(), metrics.database);
    }
    response.database_written = true;
}
