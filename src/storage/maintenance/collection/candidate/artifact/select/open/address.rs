use super::super::super::super::key::{decode_key, encode_key};
use super::super::super::address::temp_name;
use super::super::{find::Selected, CandidateError, WorkCategory};
use super::CandidateLeaf;

impl CandidateLeaf {
    pub(in crate::storage::maintenance::collection::candidate::artifact::select) fn new(
        chosen: Selected,
    ) -> Result<Self, CandidateError> {
        if chosen.category == WorkCategory::Canonical {
            let name = chosen
                .address
                .as_short()
                .ok_or(CandidateError::InvalidEvidence)?;
            Ok(Self {
                key: decode_key(&name),
                source_kind: 0,
                source_name: [0; 134],
            })
        } else {
            let source_name = temp_name(chosen.address)?;
            let name = encode_key(chosen.address.0[..32].try_into().unwrap());
            Ok(Self {
                key: decode_key(&name),
                source_kind: 1,
                source_name,
            })
        }
    }
}
