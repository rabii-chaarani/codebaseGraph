use super::super::super::super::super::super::locks::created_file_nonce;
use super::super::super::super::{history::ReceiptBinding, OriginFacts};
use crate::error::NativeError;
use std::fs::File;

pub(super) fn matches(
    index: usize,
    facts: &OriginFacts,
    binding: &ReceiptBinding,
    receipt: &File,
) -> Result<bool, NativeError> {
    Ok(binding.matches_frame(index, facts)
        && facts.receipt == binding.receipt
        && facts.directory_created
        && facts.payload_created
        && created_file_nonce(receipt)? == Some(facts.operation_nonce))
}
