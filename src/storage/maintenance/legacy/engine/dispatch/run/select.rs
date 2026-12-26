mod mode;

use super::super::super::staging_job::observe_slot;
use super::super::super::{stream, FixedControlError, MemoryBox};
use super::super::MaintenanceTarget;
use super::Request;
use crate::storage::maintenance::legacy::generations_engine::{
    is_native_payload, native_payload_mode, LegacyNativeScope,
};

pub(super) struct Observed {
    header: Option<MemoryBox<stream::LegacyStreamHeader>>,
    native_mode: Option<LegacyNativeScope>,
}

pub(super) fn observe(request: &Request<'_>) -> Result<Observed, FixedControlError> {
    let slot = observe_slot(request)?;
    let native_mode = slot
        .bound
        .metadata
        .payload()
        .filter(|payload| is_native_payload(payload))
        .map(native_payload_mode)
        .transpose()?;
    Ok(Observed {
        header: slot.header,
        native_mode,
    })
}
