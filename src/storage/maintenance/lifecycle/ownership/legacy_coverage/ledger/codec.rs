mod decode;
mod encode;

use super::Ledger;
use sha2::{Digest, Sha256};
use {
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::BYTES,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::COUNT,
};

use crate::storage::locks::identity_wire::{decode as get, encode as put};
