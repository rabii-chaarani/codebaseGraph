use super::super::super::super::StagingIssue;
use super::super::super::row::StagingRowWitness;
use super::super::super::seal::finish;
use super::super::STAGING_CHECKPOINT_BYTES;

pub(super) fn decode(
    bytes: &[u8; STAGING_CHECKPOINT_BYTES],
) -> Result<StagingRowWitness, StagingIssue> {
    let mut address = *bytes;
    address[..8].copy_from_slice(b"CGLGSR01");
    address[8] = bytes[10];
    address[9] = bytes[11];
    address[10] = bytes[12];
    address[11] = bytes[13];
    address[12] = bytes[9];
    address[13..16].fill(0);
    address[24..32].fill(0);
    address[384..736].fill(0);
    finish(&mut address);
    StagingRowWitness::decode(&address)
}
