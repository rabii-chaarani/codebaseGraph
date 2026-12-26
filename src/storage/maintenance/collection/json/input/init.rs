use sha2::{Digest, Sha256};
use std::io::Read;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};
use {
    crate::storage::maintenance::collection::json::Frame,
    crate::storage::maintenance::collection::json::JsonFailure,
    crate::storage::maintenance::collection::json::MaintenanceJsonReader,
    crate::storage::maintenance::collection::json::MAX_CONTAINERS,
};

const IO_BYTES: usize = 4096;

impl<R: Read> MaintenanceJsonReader<R> {
    pub(crate) fn new(input: R, memory: &CleanupMemory) -> Result<Self, JsonFailure> {
        let floor = std::mem::size_of::<Self>()
            .checked_add(512)
            .ok_or(JsonFailure::Resource(ResourceLimit::ArithmeticOverflow))?;
        let reservation = memory.reserve(floor)?;
        let buffer = memory.reserve(IO_BYTES)?.bytes(IO_BYTES)?;
        Ok(Self {
            input,
            buffer,
            cursor: 0,
            filled: 0,
            offset: 0,
            frames: [Frame::ArrayFirst; MAX_CONTAINERS],
            depth: 0,
            started: false,
            failed: false,
            raw_hash: Sha256::new(),
            compact_hash: Sha256::new(),
            _floor: reservation,
        })
    }
}
