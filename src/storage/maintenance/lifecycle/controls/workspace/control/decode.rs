use super::{creators, WorkspaceControl};
use {
    crate::storage::maintenance::lifecycle::controls::number,
    crate::storage::maintenance::lifecycle::controls::ControlFailure,
};

mod header;
mod sequence;

impl WorkspaceControl {
    pub(crate) fn decode(bytes: &[u8]) -> Result<Self, ControlFailure> {
        let (phase, disposition) = header::read(bytes)?;
        let mut counters = [0; 6];
        for (out, field) in counters
            .iter_mut()
            .zip(bytes[16..64].as_chunks::<8>().0.iter())
        {
            *out = number(field);
        }
        sequence::validate(phase, disposition, counters[3], counters[4])?;
        Ok(Self {
            phase,
            disposition,
            source_epoch: counters[0],
            admission_epoch: counters[1],
            child_generation: counters[2],
            registered: counters[3],
            closed: counters[4],
            sealed_source: counters[5],
            metadata_seal: bytes[64..96].try_into().unwrap(),
            metadata_creators: creators::decode(&bytes[96..])?,
        })
    }
}
