use super::*;

// Exercise real, closed producer bytes, including the catalog and metadata
// copies of each identity. Mutations affect an in-memory copy only.
pub(crate) fn check_mixed_indexes(path: &std::path::Path) {
    let memory = CleanupMemory::new(1024 * 1024).unwrap();
    let mut bytes = std::fs::read(path).unwrap();
    let mut offsets = Vec::new();
    let facts = trace_native_metadata43(bytes.as_slice(), &memory, &mut |event| {
        if let NativeMetadataEvent::Index { name, kind, .. } = event {
            if &bytes[kind.start as usize..kind.end as usize] == b"ART" {
                let start = kind.end as usize;
                offsets.extend([name.start as usize, kind.start as usize]);
                // Table ID, column, key type, primary, builtin and payload length.
                offsets.extend([0, 16, 28, 29, 30, 31].map(|n| start + n));
            }
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(facts.indexes, 2);
    check_catalog_binding(&bytes, &memory);
    assert_eq!(offsets.len(), 8);
    for at in offsets {
        bytes[at] ^= 1;
        let result = trace_native_metadata43(bytes.as_slice(), &memory, &mut |_| Ok(()));
        assert!(result.is_err(), "accepted malformed ART field at {at}");
        bytes[at] ^= 1;
    }
}

fn check_catalog_binding(bytes: &[u8], memory: &CleanupMemory) {
    let mut start = None;
    trace_native_catalog43(bytes, memory, &mut |event| {
        if let NativeCatalogEvent::Table { name, .. } = event {
            if &bytes[name.start as usize..name.end as usize] == b"Function" {
                start = Some(name.end as usize);
            }
        }
        Ok(())
    })
    .unwrap();
    let mut invalid = bytes.to_vec();
    remap(&mut invalid, start.unwrap());
    assert!(
        trace_native_catalog43(invalid.as_slice(), memory, &mut |_| Ok(())).is_err(),
        "accepted ART index with remapped id"
    );
}

fn remap(bytes: &mut [u8], start: usize) {
    // Exchange the first two physical columns while preserving uniqueness.
    // The mapping ends immediately before the serialized primary field name.
    let primary = b"\x02\0\0\0\0\0\0\0id";
    let end = start
        + bytes[start..]
            .windows(primary.len())
            .enumerate()
            .filter(|(_, field)| *field == primary)
            .nth(1)
            .unwrap()
            .0;
    let mappings = &mut bytes[end - 17 * 8..end];
    for pair in mappings.as_chunks_mut::<8>().0 {
        let id = u32::from_le_bytes(pair[..4].try_into().unwrap());
        if id <= 1 {
            pair[4..].copy_from_slice(&(1 - id).to_le_bytes());
        }
    }
}
