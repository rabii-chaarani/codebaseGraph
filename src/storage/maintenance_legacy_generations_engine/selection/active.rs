use super::LegacyNativeScope;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_admission::PreparedPrivateMetadata;
use crate::storage::maintenance_legacy_bootstrap::LegacyClosedVersion;
use crate::storage::maintenance_legacy_generations_engine::{is_native_payload, Control};
use crate::storage::maintenance_legacy_stream::LegacyStreamHeader;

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
