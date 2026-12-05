use super::super::super::super::locks::FileIdentity;
use super::super::super::{
    addresses::OWNER,
    observation::{observe_files, Observation},
};
use super::{access::OpenSource, recognition::read_bound_prefix, recognized_source_binding};
use crate::error::NativeError;

pub(super) fn observe(
    source: &OpenSource,
    nonce: [u8; 32],
) -> Result<Option<(FileIdentity, Observation)>, NativeError> {
    let Some(gate) = read_bound_prefix(&source.state, nonce) else {
        return Ok(None);
    };
    match observe_files(&source.root, &source.gate, &source.state) {
        Ok(observed) => Ok(Some((gate, observed))),
        Err(_) if recognized_source_binding(&source.root, &source.gate, &source.state, OWNER) => {
            Err(NativeError::InvalidInput(
                "legacy source publication requires recovery".into(),
            ))
        }
        Err(_) => Ok(None),
    }
}
