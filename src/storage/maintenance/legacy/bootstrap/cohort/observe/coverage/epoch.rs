use crate::storage::layout::managed::ManagedLayout;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::legacy::guard::invalid;
use crate::storage::maintenance::lifecycle::ownership::{
    observe_reference_epoch, EpochObservation, ReferenceDomain,
};
use std::path::Path;

pub(super) fn verified(path: &Path) -> Result<bool, FixedControlError> {
    let layout = ManagedLayout::new(path);
    let domain = ReferenceDomain::managed(&layout).map_err(|_| invalid(Problem::Changed))?;
    Ok(matches!(
        observe_reference_epoch(&domain).map_err(|_| invalid(Problem::Changed))?,
        EpochObservation::Verified(_)
    ))
}
