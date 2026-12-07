use super::{encode, Digest, Sha256, WORKSPACE_RETIRE_BYTES};
use crate::storage::maintenance::collection::candidate::terminal::output::work::evidence::Retirement;

pub(in crate::storage::maintenance::collection::candidate::terminal::output) fn valid(
    frame: &[u8; WORKSPACE_RETIRE_BYTES],
    work: &Retirement,
    stage: u8,
    source_epoch: u64,
    admission_epoch: u64,
) -> bool {
    let expected = encode(work, stage, source_epoch, admission_epoch);
    frame[..72] == expected[..72]
        && frame[192..257] == expected[192..257]
        && frame[257..480].iter().all(|byte| *byte == 0)
        && frame[480..] == Sha256::digest(&frame[..480])[..]
}
