use super::super::super::super::{
    files::{hash::hash_payload_checked, stable::stamp},
    OriginFacts, OriginPhase,
};
use crate::error::NativeError;
use std::fs::File;

pub(super) fn next_frame(
    mut facts: OriginFacts,
    payload: &File,
    cancel: &dyn Fn() -> bool,
) -> Result<Option<OriginFacts>, NativeError> {
    let Some(&next) = OriginPhase::ALL.get(usize::from(facts.phase.number()) + 1) else {
        return Ok(None);
    };
    facts.phase = next;
    if next == OriginPhase::Complete {
        (facts.byte_len, facts.payload_sha256) = hash_payload_checked(payload, cancel)?;
        facts.payload_stamp = Some(stamp(payload)?);
    }
    Ok(Some(facts))
}
