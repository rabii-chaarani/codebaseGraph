use std::path::PathBuf;

use super::super::super::{
    canonical_epoch::CanonicalEpochPaths, ReferenceDomain, REFERENCE_ACTIVITY_FILE,
    REFERENCE_EPOCH_FILE, REFERENCE_SERIAL_FILE,
};

pub(in crate::storage::maintenance::lifecycle::ownership::prepared_epoch) struct ControlPaths {
    root_use: PathBuf,
    cohort: PathBuf,
    epoch: PathBuf,
    activity: PathBuf,
    serial: PathBuf,
}

impl ControlPaths {
    pub(super) fn new(domain: &ReferenceDomain) -> Self {
        // All five controls live under the domain's captured artifact root.
        // The prepared frame must keep that spelling even if a later lookup
        // selects another directory.
        let root = &domain.artifact_root;
        Self {
            root_use: root.join(".use.lock"),
            cohort: root.join(".use-cohort.json"),
            epoch: root.join(REFERENCE_EPOCH_FILE),
            activity: root.join(REFERENCE_ACTIVITY_FILE),
            serial: root.join(REFERENCE_SERIAL_FILE),
        }
    }

    pub(in crate::storage::maintenance::lifecycle::ownership::prepared_epoch) fn borrow<'a>(
        &'a self,
        domain: &'a ReferenceDomain,
    ) -> CanonicalEpochPaths<'a> {
        // Pair the owned control addresses with the captured destination and
        // reference roots. Borrowing a frame performs no new path construction.
        CanonicalEpochPaths {
            root: &domain.artifact_root,
            destination: &domain.destination_root,
            writer: &domain.writer_path,
            root_use: &self.root_use,
            cohort: &self.cohort,
            epoch: &self.epoch,
            activity: &self.activity,
            serial: &self.serial,
            reference_roots: [
                domain.reference_roots[0].as_deref(),
                domain.reference_roots[1].as_deref(),
            ],
        }
    }
}
