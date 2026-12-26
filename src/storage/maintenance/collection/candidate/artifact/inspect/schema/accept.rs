use super::super::super::super::{admission, CandidateError, FixedFileStamp};
use super::super::{digest::hash_payload, File, OriginValidation};
use crate::storage::maintenance::lifecycle::origin::{OriginFacts, OriginObservation, OriginPhase};

pub(in crate::storage::maintenance::collection::candidate::artifact::inspect) fn qualify(
    observation: OriginObservation,
    receipt: File,
    stamp: FixedFileStamp,
    payload: &File,
    mode: &OriginValidation<'_>,
) -> Result<Option<OriginFacts>, CandidateError> {
    match observation {
        OriginObservation::Observed(origin)
            if matches!(origin.phase, OriginPhase::Complete | OriginPhase::Published) =>
        {
            Ok(Some(origin))
        }
        OriginObservation::Observed(mut origin) if mode.incomplete && origin.payload_created => {
            let (len, hash) = hash_payload(payload, mode.cancel)?;
            stamp.recheck(&receipt).map_err(admission)?;
            origin.byte_len = len;
            origin.payload_sha256 = hash;
            Ok(Some(origin))
        }
        _ => Ok(None),
    }
}
