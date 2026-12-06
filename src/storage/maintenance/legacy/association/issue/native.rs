use super::super::LegacyIssue;
use crate::storage::maintenance::inspection::native_projection::NativeUnknown;

pub(in crate::storage::maintenance::legacy::association) fn native_error(
    e: NativeUnknown,
) -> LegacyIssue {
    match e {
        NativeUnknown::Source(e) => e.into(),
        NativeUnknown::Cancelled => LegacyIssue::Cancelled,
        #[cfg(test)]
        NativeUnknown::SourceChanged => LegacyIssue::Changed,
        _ => LegacyIssue::Unknown,
    }
}
