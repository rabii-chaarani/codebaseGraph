mod encode;

use super::super::super::{AdmissionError, CleanupMemory, RootOriginBinding};
use super::{image, CommitFact, PreparedControlUpdate};

pub(crate) fn prepare_metadata_control(
    origin: &RootOriginBinding,
    before: CommitFact,
    payload: &[u8],
    memory: &CleanupMemory,
) -> Result<PreparedControlUpdate, AdmissionError> {
    let mut images = image::reserve(memory)?;
    let next = encode::control(images.as_mut_slice(), &origin.incarnation, before, payload)?;
    Ok(PreparedControlUpdate {
        incarnation: origin.incarnation,
        before: Some(before),
        next,
        images,
        effects: 6,
        recovery: false,
    })
}
