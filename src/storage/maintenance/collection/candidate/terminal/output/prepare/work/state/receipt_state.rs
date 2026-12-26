use super::super::super::super::work::receipt::ReceiptState;
use super::receipt::Snapshot;
use sha2::{Digest, Sha256};

pub(super) fn prepare(name: [u8; 64], receipt: &Snapshot<'_>) -> ReceiptState {
    let length = receipt.length();
    ReceiptState {
        name,
        stamp: receipt.stamp,
        nonce: receipt.nonce,
        length,
        append_offset: length,
        prefix_length: receipt.prefix.len(),
        prefix_digest: Sha256::digest(receipt.prefix).into(),
    }
}
