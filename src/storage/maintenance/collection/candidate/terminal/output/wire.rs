mod binding;
mod validate;

pub(super) const WORKSPACE_RETIRE_BYTES: usize = 512;
use crate::storage::maintenance::collection::candidate::terminal::output::work::evidence::Retirement;
use sha2::{Digest, Sha256};

pub(super) use validate::valid;

pub(super) fn encode(
    work: &Retirement,
    stage: u8,
    source: u64,
    admission_epoch: u64,
) -> [u8; WORKSPACE_RETIRE_BYTES] {
    let mut bytes = [0; WORKSPACE_RETIRE_BYTES];
    bytes[..8].copy_from_slice(b"CGWRET01");
    bytes[8] = stage;
    bytes[16..24].copy_from_slice(&source.to_le_bytes());
    bytes[24..32].copy_from_slice(&admission_epoch.to_le_bytes());
    bytes[32..40].copy_from_slice(&(work.receipt.prefix_length as u64).to_le_bytes());
    bytes[40..72].copy_from_slice(&work.receipt.prefix_digest);
    if let Some(stamp) = work.payload.stamp {
        stamp.encode_checkpoint((&mut bytes[72..152]).try_into().unwrap());
    }
    bytes[152..160].copy_from_slice(&work.payload.length.to_le_bytes());
    bytes[160..192].copy_from_slice(&work.payload.digest);
    binding::write(&mut bytes, work);
    let digest = Sha256::digest(&bytes[..480]);
    bytes[480..].copy_from_slice(&digest);
    bytes
}
