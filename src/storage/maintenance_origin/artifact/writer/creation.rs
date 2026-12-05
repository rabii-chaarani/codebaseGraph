mod payload;
mod receipt;

use super::super::super::super::locks::RootedDirectory;
use super::super::super::super::maintenance_controls::RootPublicationLease;
use super::super::{lease_scope::validated, OriginFacts, OriginPhase};
use super::OriginWriter;
use crate::error::NativeError;
use std::fs::File;

impl OriginWriter {
    pub(crate) fn create(
        lease: &RootPublicationLease<'_, '_>,
        directory: &RootedDirectory,
        payload: &File,
        key: [u8; 32],
        directory_created: bool,
        payload_created: bool,
    ) -> Result<Self, NativeError> {
        let scope = validated(lease)?;
        let birth = payload::bind(directory, payload, payload_created)?;
        let (file, identity, stamped) = receipt::create(directory, birth.operation_nonce)?;
        let facts = OriginFacts {
            scope,
            key,
            operation_nonce: birth.operation_nonce,
            directory: directory.identity(),
            payload: birth.identity,
            receipt: identity,
            directory_created,
            payload_created,
            phase: OriginPhase::Bound,
            byte_len: 0,
            payload_sha256: [0; 32],
            payload_nonce: birth.payload_nonce,
            payload_stamp: None,
            torn_tail: false,
        };
        Ok(receipt::initialize(file, facts, stamped, directory))
    }
}
