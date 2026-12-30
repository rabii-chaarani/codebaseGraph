use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::{LockMode, LockedFile};

use super::super::super::{
    absolute, reference_activity::existing as existing_lock,
    reference_epoch::observe_with_root_use, EpochObservation, ReferenceDomain, ReferenceEpoch,
};
use super::{ReferenceActivity, ReferenceMutation};

mod absent;

pub(super) fn begin(
    root: &Path,
    expected: Option<&ReferenceDomain>,
    nonblocking: bool,
    retirement: Option<&ReferenceEpoch>,
) -> Result<Option<ReferenceMutation<'static>>, NativeError> {
    let root = absolute(root)?;
    let mode = retirement.map_or(LockMode::Shared, |_| LockMode::Exclusive);
    let root_use = match existing_lock::lock(&root.join(".use.lock"), mode, nonblocking) {
        Ok(Some(guard)) => guard,
        Ok(None) => return Ok(None),
        Err(error) => return absent::untracked(&root, error).map(Some),
    };
    if let Some(epoch) = retirement {
        if !unchanged(expected, epoch, &root_use)? {
            return Ok(None);
        }
    }
    let Some(activity) = ReferenceActivity::begin(&root, expected, nonblocking, &root_use)? else {
        return Ok(None);
    };
    Ok(Some(ReferenceMutation {
        _root_use: Some(root_use),
        activity,
        borrowed_root_use: None,
    }))
}

fn unchanged(
    expected: Option<&ReferenceDomain>,
    before: &ReferenceEpoch,
    held: &LockedFile,
) -> Result<bool, NativeError> {
    let Some(domain) = expected else {
        return Ok(false);
    };
    // Windows blocks reads through a second handle while we hold the exclusive lock.
    let observed = observe_with_root_use(domain, Some(held))?;
    Ok(matches!(observed, EpochObservation::Verified(current) if &current == before))
}

#[cfg(test)]
#[test]
fn retirement_requires_the_observed_domains_own_lock() {
    use crate::storage::layout::managed::ManagedLayout;
    use crate::storage::maintenance::lifecycle::ownership::tests::{initialize_domain, observed};

    let base = crate::test_paths::unique_temp_dir("retirement-epoch");
    std::fs::create_dir(&base).unwrap();
    let base = base.canonicalize().unwrap();
    let make_domain = |name: &str| initialize_domain(&ManagedLayout::new(base.join(name))).0;
    let expected = make_domain("expected");
    let other = make_domain("other");
    let before = observed(&expected);
    let unrelated = observed(&other);
    assert!(
        begin(other.artifact_root(), Some(&expected), true, Some(&before))
            .unwrap()
            .is_none()
    );
    assert_eq!(observed(&other), unrelated);
    assert_eq!(observed(&expected), before);
    let guard = ReferenceMutation::try_begin_retirement(&expected, &before)
        .unwrap()
        .unwrap();
    assert!(guard.tracked());
    drop(guard);
    assert!(ReferenceMutation::try_begin_retirement(&expected, &before)
        .unwrap()
        .is_none());
    std::fs::remove_dir_all(base).unwrap();
}
