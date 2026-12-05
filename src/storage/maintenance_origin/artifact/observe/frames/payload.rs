mod torn;

use super::super::super::super::super::locks::created_file_nonce;
use super::super::super::{
    codec::encode, files::hash::hash_payload_checked, OriginFacts, OriginObservation,
};
use crate::error::NativeError;
use std::fs::File;

pub(super) fn verify(
    mut facts: OriginFacts,
    tail: &[u8],
    payload: &File,
    cancel: &dyn Fn() -> bool,
) -> Result<OriginObservation, NativeError> {
    if created_file_nonce(payload)? != Some(facts.payload_nonce) {
        return Ok(OriginObservation::Unknown(
            "origin_payload_incarnation_changed",
        ));
    }
    if !tail.is_empty() {
        let Some(next) = torn::next_frame(facts, payload, cancel)? else {
            return Ok(OriginObservation::Unknown("origin_extra_bytes"));
        };
        if tail != &encode(next)[..tail.len()] {
            return Ok(OriginObservation::Unknown("origin_torn_unknown_bytes"));
        }
        facts.torn_tail = true;
    }
    if facts.phase.has_completion()
        && hash_payload_checked(payload, cancel)? != (facts.byte_len, facts.payload_sha256)
    {
        return Ok(OriginObservation::Unknown(
            "origin_payload_integrity_changed",
        ));
    }
    Ok(OriginObservation::Observed(facts))
}
