mod conversion;

use crate::storage::{maintenance_budget::ResourceLimit, maintenance_json::JsonFailure};
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProjectionFailure {
    Resource(ResourceLimit),
    Json(JsonFailure),
    Io(io::ErrorKind),
    Changed,
    InvalidObject,
    InvalidString,
    InvalidNumber,
    UnsupportedNumericMode,
}
