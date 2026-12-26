use super::super::LegacyIssue;
use crate::storage::maintenance::collection::json::JsonFailure;

impl From<JsonFailure> for LegacyIssue {
    fn from(e: JsonFailure) -> Self {
        match e {
            JsonFailure::Resource(r) => Self::Resource(r),
            JsonFailure::Io(k) => Self::Io(k),
            _ => Self::Unknown,
        }
    }
}
