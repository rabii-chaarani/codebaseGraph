mod header;

use super::super::{
    binding::read::decode as decode_binding, phase::LegacyPhase,
    record::read::decode as decode_record, wire::checksum,
};
use super::{SourceCreationCapsule, SOURCE_CAPSULE_BYTES};
use {
    crate::storage::locks::FileIdentity, crate::storage::locks::FixedControlError,
    crate::storage::locks::FixedControlProblem,
};

impl SourceCreationCapsule {
    pub(in crate::storage) fn encode(&self) -> [u8; SOURCE_CAPSULE_BYTES] {
        let mut out = [0; SOURCE_CAPSULE_BYTES];
        out[..8].copy_from_slice(b"CGLGCR01");
        out[8] = self.mode;
        out[16..1040].copy_from_slice(&self.template.encode());
        out[1040..2064].copy_from_slice(&self.permission.encode());
        checksum(&mut out);
        out
    }

    pub(in crate::storage) fn decode(
        bytes: &[u8; SOURCE_CAPSULE_BYTES],
    ) -> Result<Self, FixedControlError> {
        let mode = header::read(bytes)?;
        let template = decode_binding(bytes[16..1040].try_into().unwrap())?;
        let permission = decode_record(&bytes[1040..2064], 1)?;
        let zero = FileIdentity::from_fixed_words(0, 0);
        if [template.gate, template.state, template.owner] != [zero; 3]
            || template.nonce != permission.job
            || permission.phase != LegacyPhase::Active
            || !permission.operator_pending
        {
            return Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ));
        }
        Ok(Self {
            mode,
            template,
            permission,
        })
    }
}
