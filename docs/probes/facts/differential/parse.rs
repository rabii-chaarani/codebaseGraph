use super::chunks::Chunked;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::json::{JsonFailure, MaintenanceJsonReader},
};
pub fn parsed(bytes: &[u8], chunk: usize) -> Result<([u8; 32], [u8; 32]), JsonFailure> {
    let memory = CleanupMemory::new(16384).unwrap();
    MaintenanceJsonReader::new(
        Chunked {
            bytes,
            chunk,
            interrupts: 2,
        },
        &memory,
    )?
    .finish()
}
