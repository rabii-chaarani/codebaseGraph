use super::super::super::super::locks::FixedFileStamp;
use super::super::{codec::encode, OriginFacts, OriginPhase, FRAME};
use super::OriginWriter;
use crate::error::NativeError;
use std::io::Write;

impl OriginWriter {
    pub(crate) fn writing(&mut self) -> Result<(), NativeError> {
        self.append(OriginPhase::Writing, 0, [0; 32], None)
    }
    pub(super) fn append(
        &mut self,
        phase: OriginPhase,
        len: u64,
        digest: [u8; 32],
        payload_stamp: Option<FixedFileStamp>,
    ) -> Result<(), NativeError> {
        if !self.usable
            || phase.number() != self.facts.phase.number() + 1
            || self.file.metadata()?.len() != u64::from(phase.number()) * FRAME as u64
        {
            return Err(NativeError::InvalidInput(
                "artifact_origin_nonmonotone_phase".into(),
            ));
        }
        self.usable = false;
        let facts = OriginFacts {
            phase,
            byte_len: len,
            payload_sha256: digest,
            payload_stamp,
            ..self.facts
        };
        self.file.write_all(&encode(facts))?;
        self.file.sync_all()?;
        self.facts = facts;
        self.usable = true;
        Ok(())
    }
}
