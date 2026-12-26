mod record;
mod summary;

use sha2::{Digest, Sha256};

pub(super) struct Account {
    payloads: u64,
    rows: u64,
    digest: Sha256,
}

impl Account {
    pub(super) fn new() -> Self {
        Self {
            payloads: 0,
            rows: 0,
            digest: Sha256::new(),
        }
    }
}
