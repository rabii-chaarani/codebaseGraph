use super::super::{ByteSource, CleanupMemory, MemoryReservation, ValidationIssue};
use crate::artifact_store::codec::{Frame, MAGIC};
use crate::storage::maintenance::collection::budget::ReservedBytes;
use std::cell::RefCell;
use std::io::{self, BufReader, Read};

mod cursor;
mod input;
mod primary;
struct Primary<E>(std::cell::Cell<Option<E>>);

const PAGE: usize = 64 * 1024;
type Stream<'a> = Frame<BufReader<Input<'a>>>;

struct Input<'a> {
    physical: &'a dyn ByteSource,
    offset: u64,
    cancel: &'a dyn Fn() -> bool,
}

struct Cursor<'a> {
    stream: Stream<'a>,
    page: ReservedBytes,
    start: u64,
    end: u64,
}

// Logical offsets belong to the JSON stream. Identity and ownership evidence
// always use the physical source. No extra artifact descriptor is retained.
pub(in crate::storage::maintenance::legacy::association) struct View<'a, T> {
    source: T,
    primary: Primary<ValidationIssue>,
    cancel: &'a dyn Fn() -> bool,
    len: u64,
}
pub(in crate::storage::maintenance::legacy::association) type Spool<'a> = View<'a, std::fs::File>;
pub(in crate::storage::maintenance::legacy::association) type Decoded<'a> = View<'a, Replay<'a>>;
pub(in crate::storage::maintenance::legacy::association) struct Replay<'a> {
    physical: &'a dyn ByteSource,
    cursor: RefCell<Cursor<'a>>,
    _codec: MemoryReservation,
}
mod open;
mod source;
mod spool;
#[cfg(test)]
mod tests;

pub(in crate::storage::maintenance::legacy::association) fn scan<T>(
    physical: &dyn ByteSource,
    view: &Option<Spool<'_>>,
    run: impl FnOnce(&dyn ByteSource) -> Result<T, super::super::LegacyIssue>,
) -> Result<T, super::super::LegacyIssue> {
    match view {
        Some(decoded) => decoded.primary.finish(run(decoded)),
        None => run(physical),
    }
}
#[cfg(test)]
mod scans;
