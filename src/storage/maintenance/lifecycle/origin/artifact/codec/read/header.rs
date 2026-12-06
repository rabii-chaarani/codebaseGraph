use super::super::super::super::wire::{checksum_matches, field};
use super::super::super::{OriginPhase, FRAME};
use super::super::CHECKSUM;

pub(super) fn phase(bytes: &[u8; FRAME]) -> Option<OriginPhase> {
    let phase = *OriginPhase::ALL.get(usize::from(bytes[24]))?;
    if &bytes[..8] != b"CGORIG01"
        || u64::from_le_bytes(field(bytes, 8)) != 2
        || u64::from_le_bytes(field(bytes, 16)) != 1
        || bytes[25] > 3
        || bytes[26..32]
            .iter()
            .chain(&bytes[408..480])
            .any(|byte| *byte != 0)
        || !checksum_matches(bytes, CHECKSUM)
    {
        return None;
    }
    let nonces = [field::<32>(bytes, 32), field(bytes, 96), field(bytes, 376)];
    (!nonces.contains(&[0; 32])).then_some(phase)
}
