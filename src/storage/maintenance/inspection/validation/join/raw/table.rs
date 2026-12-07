use crate::storage::maintenance::inspection::validation::ReservedBytes;

use std::cell::Cell;

mod aggregate;
mod lookup;
mod row;
mod storage;
mod verify;

pub(super) use row::Row;

const SLOT: usize = 128;

pub(super) struct Table {
    bytes: ReservedBytes,
    pub(super) capacity: usize,
    pub(super) probes: Cell<u64>,
}
