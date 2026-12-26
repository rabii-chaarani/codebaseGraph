use super::{invalid, payload, Control, FixedControlError, Job, LegacyStreamHeader, FRAME_BYTES};

pub(super) fn original(
    bytes: &[u8],
    control: &Control,
    job: &Job,
) -> Result<LegacyStreamHeader, FixedControlError> {
    let original = LegacyStreamHeader::decode(&bytes[104..2152])?;
    payload::validate_native_payload(
        &bytes[96..FRAME_BYTES - 32],
        job,
        job.owner.as_ref().unwrap().closed_version(),
        &original,
    )?;
    if original.committed_end() != control.offset
        || bytes[16..48] != original.context_digest()
        || bytes[64..96] != original.chain_digest()
        || u64::from_le_bytes(bytes[48..56].try_into().unwrap()) != original.sequence()
    {
        return Err(invalid());
    }
    Ok(original)
}
