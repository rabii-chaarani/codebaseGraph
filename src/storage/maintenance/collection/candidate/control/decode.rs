mod active;

use super::super::CandidateError;
use super::{Control, CONTROL_BYTES};
use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;
use crate::storage::maintenance::{MaintenanceCursor, CURSOR_BYTES};

impl Control {
    pub(in crate::storage::maintenance::collection::candidate) fn decode(
        payload: &[u8],
        scope: RootOriginBinding,
    ) -> Result<Self, CandidateError> {
        if payload.len() == CURSOR_BYTES {
            return Ok(Self {
                leaf: None,
                cursor: decode_cursor(payload, scope)?,
            });
        }
        if payload == b"CGBUILD1" {
            return Ok(Self {
                leaf: None,
                cursor: MaintenanceCursor::new(scope.incarnation),
            });
        }
        if payload.len() != CONTROL_BYTES || &payload[..8] != b"CGCAND01" {
            return Err(CandidateError::InvalidEvidence);
        }
        let leaf = active::decode((&payload[8..520]).try_into().unwrap(), scope)?;
        let cursor = decode_cursor(&payload[520..], scope)?;
        Ok(Self { leaf, cursor })
    }
}

fn decode_cursor(
    bytes: &[u8],
    scope: RootOriginBinding,
) -> Result<MaintenanceCursor, CandidateError> {
    MaintenanceCursor::decode(bytes.try_into().unwrap(), scope.incarnation)
        .map_err(|_| CandidateError::InvalidEvidence)
}
