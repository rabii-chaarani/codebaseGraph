use super::super::{finish, number, CommitFact, ControlFailure, COMMIT_BYTES, COMMIT_MAGIC};
use super::validate::validate;

pub(crate) fn encode_commit(
    bytes: &mut [u8],
    incarnation: &[u8; 32],
    fact: CommitFact,
) -> Result<(), ControlFailure> {
    if bytes.len() != COMMIT_BYTES || fact.active > 1 {
        return Err(ControlFailure::Size);
    }
    bytes.fill(0);
    bytes[..8].copy_from_slice(COMMIT_MAGIC);
    bytes[8..40].copy_from_slice(incarnation);
    bytes[40..48].copy_from_slice(&fact.generation.to_le_bytes());
    bytes[48..56].copy_from_slice(&(fact.active as u64).to_le_bytes());
    bytes[56..88].copy_from_slice(&fact.slot_digest);
    finish(bytes);
    Ok(())
}
pub(crate) fn decode_commit(
    bytes: &[u8],
    incarnation: &[u8; 32],
) -> Result<CommitFact, ControlFailure> {
    let bytes = validate(bytes, COMMIT_BYTES, COMMIT_MAGIC, incarnation)?;
    let active = usize::try_from(number(&bytes[48..56])).map_err(|_| ControlFailure::Size)?;
    if active > 1 || bytes[88..96].iter().any(|b| *b != 0) {
        return Err(ControlFailure::Size);
    }
    Ok(CommitFact {
        generation: number(&bytes[40..48]),
        active,
        slot_digest: bytes[56..88].try_into().unwrap(),
    })
}
