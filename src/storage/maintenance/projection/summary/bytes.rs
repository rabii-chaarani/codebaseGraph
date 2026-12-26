use crate::protocol::{MaintenanceByteBucket, MaintenanceBytes, MaintenanceCategoryBytes};
use crate::storage::inventory::measurement::{Bucket, Measurement};

pub(super) fn from_measurement(measurement: &Measurement) -> MaintenanceBytes {
    MaintenanceBytes {
        total: bucket(measurement.total),
        retained: bucket(measurement.retained),
        deferred: bucket(measurement.deferred),
        unknown: bucket(measurement.unknown),
        by_category: MaintenanceCategoryBytes {
            active_graph: bucket(measurement.categories[0]),
            active_cache: bucket(measurement.categories[1]),
            leased_generation: bucket(measurement.categories[2]),
            live_run: bucket(measurement.categories[3]),
            recovery_evidence: bucket(measurement.categories[4]),
            artifact_temporary: bucket(measurement.categories[5]),
            legacy_staging: bucket(measurement.categories[6]),
            retired_direct: bucket(measurement.categories[7]),
            coordination: bucket(measurement.categories[8]),
            unknown: bucket(measurement.categories[9]),
        },
        ..MaintenanceBytes::default()
    }
}

fn bucket(value: Bucket) -> MaintenanceByteBucket {
    MaintenanceByteBucket {
        logical_bytes: value.logical,
        allocated_bytes: value.allocated,
    }
}
