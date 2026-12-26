use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::generations_engine::{
    invalid, Job, LegacyNativeScope, NAMES,
};
pub(in crate::storage::maintenance::legacy::generations_engine) fn leaf_name(
    job: &Job,
    index: u16,
) -> Result<Vec<u8>, FixedControlError> {
    let index = usize::from(index);
    if index >= NAMES.len() {
        return Err(invalid());
    }
    if job.mode == LegacyNativeScope::ManagedGeneration || index == 1 || index >= 12 {
        return Ok(NAMES[index].to_vec());
    }
    let base = job
        .scope
        .database_path()
        .file_name()
        .ok_or_else(invalid)?
        .as_encoded_bytes();
    let mut name = base.to_vec();
    if index != 0 {
        name.extend_from_slice(&NAMES[index][b"graph.ldb".len()..]);
    }
    Ok(name)
}

pub(in crate::storage::maintenance::legacy::generations_engine) fn key_name(
    key: [u8; 32],
) -> [u8; 64] {
    let mut out = [0; 64];
    for (i, b) in key.iter().enumerate() {
        out[i * 2] = b"0123456789abcdef"[(b >> 4) as usize];
        out[i * 2 + 1] = b"0123456789abcdef"[(b & 15) as usize];
    }
    out
}
