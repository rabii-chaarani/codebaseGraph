use crate::storage::locks::LockedFile;

use super::{ArtifactRootProducerBinding, ReferenceActivity, ReferenceEpoch};

pub(in crate::storage::maintenance::lifecycle::ownership::reference_activity::begin::update) fn uncovered(
    activity: LockedFile,
) -> ReferenceActivity {
    ReferenceActivity {
        guard: Some(activity),
        #[cfg(test)]
        reason: Some("reference_coverage_unverified".into()),
        producer_binding: None,
    }
}

pub(in crate::storage::maintenance::lifecycle::ownership::reference_activity::begin::update) fn outcome(
    activity: LockedFile,
    epoch: &ReferenceEpoch,
    mismatch: bool,
) -> ReferenceActivity {
    ReferenceActivity {
        guard: Some(activity),
        #[cfg(test)]
        reason: mismatch.then(|| "reference_domain_mismatch".into()),
        producer_binding: (!mismatch).then_some(ArtifactRootProducerBinding {
            root: epoch.record.root,
            coordination: epoch.record.use_lock,
            incarnation: epoch.record.use_incarnation,
            cohort: epoch.record.cohort,
        }),
    }
}
