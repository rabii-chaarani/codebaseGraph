use super::{native_error, ByteSource, CleanupMemory, LegacyIssue};
use crate::storage::maintenance::inspection::native_projection::{
    trace_native_catalog43, NativeUnknown,
};

mod capture;
pub(in crate::storage::maintenance::legacy::association) mod schema;
mod verify;

pub(crate) use schema::endpoints::staging_endpoint_allowed;

pub(super) fn recognize_catalog(
    source: &dyn ByteSource,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<(), LegacyIssue> {
    let _floor = memory.reserve(capture::RESERVATION_BYTES)?;
    let mut catalog = capture::empty();
    let result = trace_native_catalog43(source, memory, &mut |event| {
        if cancel() {
            return Err(NativeUnknown::Cancelled);
        }
        capture::record(&mut catalog, source, event).map_err(capture::trace_error)
    })
    .map_err(native_error)?;
    verify::complete(&catalog, result.tables, result.nodes)
}
