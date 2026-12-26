use std::path::Path;

use crate::storage::inventory::MaintenanceTarget;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

use super::super::statistics::UNKNOWN;
use super::references::KeyIndex;
use super::selection;
use super::{Measurement, Slots, Walker};

/// Construct the bounded per-observation state. Each table owns its reserve
/// until all roots have been visited, so aliases are deduplicated across
/// separate visits.
impl<'a> Walker<'a> {
    pub(in crate::storage::inventory::measurement) fn new(
        target: &'a MaintenanceTarget,
        artifacts: Option<&'a Path>,
        memory: &'a CleanupMemory,
        cancel: &'a dyn Fn() -> bool,
    ) -> Result<Self, ResourceLimit> {
        Ok(Self {
            memory,
            cancel,
            ids: Slots::new(memory)?,
            references: KeyIndex::new(memory)?,
            measurement: Measurement {
                complete: true,
                ..Measurement::default()
            },
            unknown_sizes: false,
            selection: selection::from_target(target, artifacts),
        })
    }

    pub(in crate::storage::inventory::measurement) fn mark_unmeasurable(&mut self) {
        self.measurement.complete = false;
        self.unknown_sizes = true;
    }
}

impl Walker<'_> {
    pub(in crate::storage::inventory::measurement) fn finish(mut self) -> Measurement {
        self.measurement.complete &= self.measurement.references_complete && !(self.cancel)();
        if self.unknown_sizes {
            for bucket in [
                &mut self.measurement.total,
                &mut self.measurement.unknown,
                &mut self.measurement.categories[UNKNOWN],
            ] {
                bucket.logical = None;
                bucket.allocated = None;
            }
        }
        self.measurement
    }
}
