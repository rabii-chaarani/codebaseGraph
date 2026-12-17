use super::chunks::Chunked;
use super::span::check_span;
use sha2::{Digest, Sha256};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::json::MaintenanceJsonReader,
};
pub fn check_tokens(bytes: &[u8], chunk: usize) {
    let memory = CleanupMemory::new(16384).unwrap();
    let mut reader = MaintenanceJsonReader::new(
        Chunked {
            bytes,
            chunk,
            interrupts: 1,
        },
        &memory,
    )
    .unwrap();
    let mut last = 0;
    while let Some(token) = reader.next_token().unwrap() {
        assert!(token.start >= last && token.start < token.end && token.end <= bytes.len() as u64);
        last = token.end;
        let span = &bytes[token.start as usize..token.end as usize];
        check_span(token.kind, span);
    }
    assert_eq!(
        reader.finish().unwrap().0,
        <[u8; 32]>::from(Sha256::digest(bytes))
    );
}
