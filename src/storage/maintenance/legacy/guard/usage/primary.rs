mod access;
mod bound;
mod recognition;

use super::super::observation::Observation;
use super::LegacySourceUseGuard;
use crate::error::NativeError;
use std::path::Path;

pub(super) use recognition::recognized_source_binding;

pub(super) fn observe(
    parent: &Path,
) -> Result<Option<(LegacySourceUseGuard, Observation)>, NativeError> {
    let Some(gate) = access::shared_gate(parent)? else {
        return Ok(None);
    };
    // A genuine bound cohort defers primary access when publication is torn.
    let Some(nonce) = gate.coordination_incarnation()? else {
        return Ok(None);
    };
    let Some(source) = access::open(parent)? else {
        return Ok(None);
    };
    let Some((bound_gate, observed)) = bound::observe(&source, nonce)? else {
        return Ok(None);
    };
    super::source_guard::verify_gate(&gate, bound_gate)?;
    let guard = LegacySourceUseGuard {
        gate,
        state: source.state,
        _root_pin: source.root.pin_handle()?,
        state_stamp: observed.state_stamp,
        root: parent.to_owned(),
        nonce,
    };
    Ok(Some((guard, observed)))
}
