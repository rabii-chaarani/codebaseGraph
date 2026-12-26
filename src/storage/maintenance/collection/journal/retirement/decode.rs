mod source;
mod validation;

use super::{scope, RetirementLeaf, RetirementStage, RETIREMENT_FRAME_BYTES};
use {
    crate::storage::maintenance::collection::journal::record,
    crate::storage::maintenance::collection::journal::CodecIssue,
};

impl RetirementLeaf {
    pub(crate) fn decode(b: &[u8; RETIREMENT_FRAME_BYTES]) -> Result<Self, CodecIssue> {
        validation::check_layout(b)?;
        let stage = RetirementStage::decode(b[8])?;
        let u = |offset| record::read_u64(b, offset);
        let id = |offset| record::read_identity(b, offset);
        if u(24) != (stage as u64) - 1 {
            return Err(CodecIssue::Transition);
        }
        source::check_source_name(b)?;
        Ok(Self {
            stage,
            source_epoch: u(16),
            stage_generation: u(24),
            stream_offset: u(32),
            key: b[40..72].try_into().unwrap(),
            directory: id(72),
            payload: id(88),
            receipt: id(104),
            scope: scope::decode(b),
            operation: b[216..248].try_into().unwrap(),
            byte_len: u(248),
            digest: b[256..288].try_into().unwrap(),
            directory_created: b[288] != 0,
            receipt_digest: b[289..321].try_into().unwrap(),
            source_kind: b[321],
            source_name: b[322..456].try_into().unwrap(),
        })
    }
}
