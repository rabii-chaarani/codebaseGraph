use super::super::super::super::inspect::{validate_origin, OriginValidation};
use super::super::Active;
use crate::storage::maintenance::collection::candidate::CandidateError;
use std::fs::File;

impl Active<'_> {
    pub(in crate::storage::maintenance::collection::candidate::artifact::resume::active) fn verify_payload(
        &self,
        file: &File,
        detached: bool,
        verify_identity: bool,
    ) -> Result<[u8; 32], CandidateError> {
        let proof = &self.resumed;
        let (origin, digest) = validate_origin(
            &proof.slot.root,
            &self.handles.directory,
            file,
            proof.leaf.key,
            proof.probe.memory,
            OriginValidation {
                incomplete: proof.leaf.source_kind == 1,
                detached,
                cancel: proof.probe.cancel,
            },
        )?
        .ok_or(CandidateError::InvalidEvidence)?;
        if digest != proof.leaf.receipt_digest
            || origin.payload_sha256 != proof.leaf.digest
            || origin.byte_len != proof.leaf.byte_len
            || verify_identity && origin.payload != proof.leaf.payload
        {
            return Err(CandidateError::Stale);
        }
        Ok(origin.payload_nonce)
    }
}
