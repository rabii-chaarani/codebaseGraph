mod conversion;

use std::io;
use {
    crate::storage::maintenance::collection::budget::ResourceLimit,
    crate::storage::maintenance::collection::json::JsonFailure,
};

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
