use crate::storage::locks::FileIdentity;
use sha2::{Digest, Sha256};

pub(crate) fn workspace_receipt_nonce(
    root: [u8; 32],
    parent: FileIdentity,
    output: FileIdentity,
    operation: [u8; 32],
) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"CGW-RECEIPT-01");
    hash.update(root);
    super::super::name::append_output(&mut hash, parent, output, &operation);
    hash.finalize().into()
}
