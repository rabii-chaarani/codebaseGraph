use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::ReferenceDomain;

pub(in crate::storage::maintenance::lifecycle::ownership) fn record_direct_address(
    domain: &mut ReferenceDomain,
    addresses: [PathBuf; 2],
) {
    domain.scope.address = direct(&addresses);
    domain.raw_address = Some(addresses);
}

pub(super) fn direct(addresses: &[PathBuf; 2]) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(addresses[0].as_os_str().as_encoded_bytes());
    hash.update([0]);
    hash.update(addresses[1].as_os_str().as_encoded_bytes());
    hash.finalize().into()
}

pub(super) fn writer(path: &Path) -> [u8; 32] {
    Sha256::digest(path.as_os_str().as_encoded_bytes()).into()
}
