mod creation;

use super::super::super::{codec::decode, history::ReceiptBinding, OriginFacts, FRAME, MAX_BYTES};
use crate::error::NativeError;
use std::fs::File;

pub(super) fn observe(
    bytes: &[u8; MAX_BYTES],
    binding: &ReceiptBinding,
    receipt: &File,
) -> Result<Option<[u8; 32]>, NativeError> {
    let mut previous: Option<OriginFacts> = None;
    for (index, image) in bytes.chunks_exact(FRAME).enumerate() {
        let Some(facts) = decode(image.try_into().unwrap()) else {
            return Ok(None);
        };
        if !creation::matches(index, &facts, binding, receipt)? {
            return Ok(None);
        }
        if previous.is_some_and(|old| !continues(facts, old, index)) {
            return Ok(None);
        }
        previous = Some(facts);
    }
    Ok(previous.map(|facts| facts.operation_nonce))
}

fn continues(facts: OriginFacts, old: OriginFacts, index: usize) -> bool {
    facts.same_operation(old)
        && (index != 3
            || (facts.same_completed_payload(old) && facts.payload_stamp == old.payload_stamp))
}
