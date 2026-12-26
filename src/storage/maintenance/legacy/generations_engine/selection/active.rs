use super::LegacyNativeScope;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion;
use crate::storage::maintenance::legacy::stream::LegacyStreamHeader;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;
use {
    crate::storage::maintenance::legacy::generations_engine::is_native_payload,
    crate::storage::maintenance::legacy::generations_engine::Control,
};

pub(super) struct ActiveSource {
    pub(super) version: Option<LegacyClosedVersion>,
    pub(super) name: [u8; 128],
    pub(super) len: usize,
}

pub(super) fn observe(
    metadata: &PreparedPrivateMetadata,
    mode: LegacyNativeScope,
) -> Result<Option<ActiveSource>, FixedControlError> {
    let control = metadata
        .payload()
        .filter(|bytes| is_native_payload(bytes))
        .map(Control::decode)
        .transpose()?;
    if let Some(control) = control {
        if control.mode != mode {
            return Ok(None);
        }
        return Ok(Some(ActiveSource {
            version: Some(control.source),
            name: control.member,
            len: usize::from(control.member_len),
        }));
    }
    let version = metadata
        .payload()
        .and_then(|bytes| LegacyStreamHeader::decode(bytes).ok())
        .and_then(|header| header.source_version());
    Ok(Some(ActiveSource {
        version,
        name: [0; 128],
        len: 0,
    }))
}
