use crate::storage::maintenance::collection::backup::{
    changed, FixedControlError, RetainedAssociationPrefix,
};

pub(in crate::storage::maintenance::collection::backup) fn retained_prefix_len(
    prefix: Option<RetainedAssociationPrefix>,
    stage: u8,
    stream_len: u64,
) -> Result<Option<u64>, FixedControlError> {
    let Some(prefix) = prefix else {
        return if stream_len == 0 {
            Ok(None)
        } else {
            Err(changed())
        };
    };
    if stage == 4 && stream_len == 0 {
        return Ok(None);
    }
    if stream_len != prefix.len {
        return Err(changed());
    }
    Ok(Some(prefix.len))
}
