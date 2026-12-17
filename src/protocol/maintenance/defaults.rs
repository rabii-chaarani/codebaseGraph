use super::{MaintenanceBytes, MaintenanceSummary};

impl Default for MaintenanceSummary {
    fn default() -> Self {
        Self {
            requested: false,
            running: false,
            pending: true,
            observed_at_unix_ms: None,
            observation_age_ms: None,
            inventory_status: None,
            measurement_complete: false,
            observation_complete: false,
            bytes: MaintenanceBytes::default(),
            reasons: vec!["maintenance_not_observed".to_string()],
            errors: Vec::new(),
            last_attempt: None,
        }
    }
}
