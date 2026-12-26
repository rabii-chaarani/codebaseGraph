mod state;

use super::super::mutation::{immediate::publish_record, SourceTransition};
use super::{exclusion, target::Target, SourceAddress};
use crate::storage::maintenance::collection::budget::MutationGrant;
use {crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlScratch};

pub(super) fn reactivate(
    address: &SourceAddress<'_>,
    target: &Target,
    scratch: &mut FixedControlScratch,
) -> Result<(), FixedControlError> {
    let gate = exclusion::gate(&target.root)?;
    let mut grant = MutationGrant::start();
    let Some(mut observed) = state::recover(target, &gate, &mut grant)? else {
        return Ok(());
    };
    let _family = exclusion::lock_family(address.parent, scratch)?;
    let _native = exclusion::lock_native(address, scratch)?;
    let (_artifact, _artifact_use) = exclusion::lock_artifact(
        &target.root,
        &target.binding.cache[..target.binding.cache_len],
        observed.record.cache,
        observed.record.root_use,
    )?;
    state::reactivate(&mut observed)?;
    publish_record(
        &target.state,
        SourceTransition::new(target.binding, observed.commit, observed.record),
        &mut grant,
    )?;
    Ok(())
}
