use serde::{Deserialize, Serialize};

/// Compact cached maintenance measurements. Unknown bytes remain JSON null.
#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct MaintenanceByteBucket {
    pub logical_bytes: Option<u64>,
    pub allocated_bytes: Option<u64>,
}

/// Fixed categories make absence of an observation explicit for every category.
#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct MaintenanceCategoryBytes {
    pub active_graph: MaintenanceByteBucket,
    pub active_cache: MaintenanceByteBucket,
    pub leased_generation: MaintenanceByteBucket,
    pub live_run: MaintenanceByteBucket,
    pub recovery_evidence: MaintenanceByteBucket,
    pub artifact_temporary: MaintenanceByteBucket,
    pub legacy_staging: MaintenanceByteBucket,
    pub retired_direct: MaintenanceByteBucket,
    pub coordination: MaintenanceByteBucket,
    pub unknown: MaintenanceByteBucket,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct MaintenanceBytes {
    pub total: MaintenanceByteBucket,
    pub retained: MaintenanceByteBucket,
    pub potential_reclamation: MaintenanceByteBucket,
    pub deferred: MaintenanceByteBucket,
    pub unknown: MaintenanceByteBucket,
    pub by_category: MaintenanceCategoryBytes,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MaintenanceInventoryStatus {
    Complete,
    Partial,
    Busy,
    Missing,
    Invalid,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MaintenanceAttemptStatus {
    Complete,
    Partial,
    Deferred,
    Missing,
    Invalid,
}

/// Metrics are unknown until this attempt completes. A running attempt must not
/// reuse metrics from a prior attempt with its newer start time.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct MaintenanceAttempt {
    pub started_at_unix_ms: u64,
    pub finished_at_unix_ms: Option<u64>,
    pub status: Option<MaintenanceAttemptStatus>,
    pub attempted_entries: Option<usize>,
    pub deleted_entries: Option<usize>,
    pub reclaimed_allocated_bytes: Option<u64>,
    pub continuation_phase: Option<String>,
}

/// Additive health/materialization presentation, independent of legacy
/// `cleanup_pending`. This contains no inventory entries or storage authority.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct MaintenanceSummary {
    pub requested: bool,
    pub running: bool,
    pub pending: bool,
    pub observed_at_unix_ms: Option<u64>,
    pub observation_age_ms: Option<u64>,
    pub inventory_status: Option<MaintenanceInventoryStatus>,
    pub measurement_complete: bool,
    pub observation_complete: bool,
    pub bytes: MaintenanceBytes,
    pub reasons: Vec<String>,
    pub errors: Vec<String>,
    pub last_attempt: Option<MaintenanceAttempt>,
}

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
