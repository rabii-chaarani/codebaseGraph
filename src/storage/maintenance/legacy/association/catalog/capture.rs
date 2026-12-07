use super::{LegacyIssue, NativeUnknown};
use crate::storage::maintenance::inspection::validation::ValidationIssue;

mod events;
mod initialize;
pub(super) mod state;

pub(super) use events::record;
pub(super) use initialize::{empty, RESERVATION_BYTES};

pub(super) fn trace_error(e: LegacyIssue) -> NativeUnknown {
    match e {
        LegacyIssue::Resource(r) => NativeUnknown::Source(ValidationIssue::Resource(r)),
        LegacyIssue::Cancelled => NativeUnknown::Cancelled,
        _ => NativeUnknown::UnsupportedLayout,
    }
}
