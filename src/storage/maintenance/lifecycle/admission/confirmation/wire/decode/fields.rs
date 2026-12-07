use super::super::words::get_id;
use super::super::{invalid, AdmissionError, FileIdentity, FixedFileStamp, Problem};

pub(super) fn stamp(
    input: &[u8; 512],
    index: usize,
) -> Result<Option<FixedFileStamp>, AdmissionError> {
    let offset = 16 + index * 80;
    let bytes = &input[offset..offset + 80];
    if input[8 + index] == 1 {
        return FixedFileStamp::decode_checkpoint(bytes.try_into().unwrap()).map(Some);
    }
    absent(bytes)
}

pub(super) fn cache(
    input: &[u8; 512],
    index: usize,
) -> Result<Option<FileIdentity>, AdmissionError> {
    let offset = 176 + index * 16;
    let bytes = &input[offset..offset + 16];
    if input[10 + index] == 1 {
        return Ok(Some(get_id(bytes)));
    }
    absent(bytes)
}

pub(super) fn absent<T>(bytes: &[u8]) -> Result<Option<T>, AdmissionError> {
    if bytes.iter().all(|byte| *byte == 0) {
        Ok(None)
    } else {
        Err(invalid(Problem::InvalidRecord))
    }
}
