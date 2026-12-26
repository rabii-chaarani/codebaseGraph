use super::*;
fn m(page: u32, values: u64, value: u64, compression: u8) -> NativePrimitiveMetadata {
    let mut min = [0; 16];
    min[..8].copy_from_slice(&value.to_le_bytes());
    NativePrimitiveMetadata {
        page,
        pages: if page == INVALID_PAGE { 0 } else { 1 },
        values,
        min,
        max: min,
        compression,
    }
}
fn put(out: &mut Vec<u8>, m: NativePrimitiveMetadata) {
    out.extend(m.page.to_le_bytes());
    out.extend(m.pages.to_le_bytes());
    out.extend(m.values.to_le_bytes());
    out.extend(m.min);
    out.extend(m.max);
    out.push(m.compression);
}
fn child(out: &mut Vec<u8>, logical: u8, physical: u8, m: NativePrimitiveMetadata) {
    out.extend([logical, physical, 0]);
    put(out, m);
    out.extend([1, 0]);
}
fn segment(out: &mut Vec<u8>, page: u32, len: u64, null: bool, index: u64) {
    out.extend([50, 20, 0]);
    put(out, m(INVALID_PAGE, 1, 0, 0));
    out.extend([1, 1]);
    put(out, m(INVALID_PAGE, 1, u64::from(null), 3));
    child(out, 28, 7, m(INVALID_PAGE, 1, index, 3));
    child(out, 27, 6, m(INVALID_PAGE, 1, 0, 3));
    child(out, 30, 9, m(page, len, 0, 0));
}
#[test]
fn dc_native_dictionary_segment_advance_retained_locator_null_empty_and_invalid_index() {
    let memory = CleanupMemory::new(100_000).unwrap();
    let mut metadata = vec![1];
    metadata.extend(4u64.to_le_bytes());
    segment(&mut metadata, 1, 3, false, 0);
    segment(&mut metadata, 2, 3, false, 0);
    segment(&mut metadata, INVALID_PAGE, 0, false, 0);
    segment(&mut metadata, INVALID_PAGE, 0, true, 99);
    let mut bytes = vec![0; 30 * 4096];
    bytes[..metadata.len()].copy_from_slice(&metadata);
    bytes[4096..4099].copy_from_slice(b"one");
    bytes[8192..8195].copy_from_slice(b"two");
    let header = NativeHeader43Facts {
        catalog: NativePageRange {
            start: 20,
            count: 1,
        },
        metadata: NativePageRange {
            start: 21,
            count: 1,
        },
        database_id: [0; 16],
        data_file_pages: 30,
        available_pages: 30,
    };
    let mut cursor = ColumnCursor::new(
        bytes.as_slice(),
        crate::storage::maintenance::inspection::validation::Span {
            start: 0,
            end: metadata.len() as u64,
        },
    )
    .unwrap();
    let mut scratch = NativeDataScratch::new();
    let retained = cursor.value(0, header, &mut scratch).unwrap().unwrap();
    let second = cursor.value(1, header, &mut scratch).unwrap().unwrap();
    for (l, text) in [(retained, b"one"), (second, b"two")] {
        let source = NativeStringSource::new(bytes.as_slice(), l, &memory).unwrap();
        let mut actual = [0; 3];
        source.read_at(0, &mut actual).unwrap();
        assert_eq!(&actual, text);
    }
    assert_eq!(
        cursor
            .value(2, header, &mut scratch)
            .unwrap()
            .unwrap()
            .length,
        0
    );
    assert_eq!(cursor.value(3, header, &mut scratch).unwrap(), None);
    let mut metadata = vec![1];
    metadata.extend(1u64.to_le_bytes());
    segment(&mut metadata, 1, 3, false, 2);
    let mut cursor = ColumnCursor::new(
        metadata.as_slice(),
        crate::storage::maintenance::inspection::validation::Span {
            start: 0,
            end: metadata.len() as u64,
        },
    )
    .unwrap();
    assert!(cursor.value(0, header, &mut scratch).is_err());
}
#[test]
fn dc_native_metadata_preserves_terminal_source_cancellation_instead_of_retry() {
    struct Cancel;
    impl ByteSource for Cancel {
        fn len(&self) -> u64 {
            5000
        }
        fn read_at(&self, _: u64, _: &mut [u8]) -> Result<usize, ValidationIssue> {
            Err(ValidationIssue::Io(std::io::ErrorKind::Interrupted))
        }
    }
    let memory = CleanupMemory::new(100_000).unwrap();
    assert_eq!(
        metadata_canonical_key(&Cancel, &memory),
        Err(NativeUnknown::Source(ValidationIssue::Io(
            std::io::ErrorKind::Interrupted
        )))
    );
}
