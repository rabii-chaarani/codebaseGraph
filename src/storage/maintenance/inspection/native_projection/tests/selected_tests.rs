use super::*;
use {
    crate::storage::maintenance::inspection::validation::key_stream_hash,
    crate::storage::maintenance::inspection::validation::KeyEncoding,
    crate::storage::maintenance::inspection::validation::Span,
};
fn meta(
    page: u32,
    pages: u32,
    values: u64,
    min: u64,
    max: u64,
    compression: u8,
) -> NativePrimitiveMetadata {
    let mut lo = [0; 16];
    let mut hi = [0; 16];
    lo[..8].copy_from_slice(&min.to_le_bytes());
    hi[..8].copy_from_slice(&max.to_le_bytes());
    NativePrimitiveMetadata {
        page,
        pages,
        values,
        min: lo,
        max: hi,
        compression,
    }
}
fn packed(width: u8, offset: u64, count: usize) -> (Vec<u8>, NativePrimitiveMetadata, Vec<u64>) {
    let per = 32768 / usize::from(width);
    let pages = count.div_ceil(per);
    let mut bytes = vec![0; (pages + 1) * 4096];
    let mask = if width == 64 {
        u64::MAX
    } else {
        (1u64 << width) - 1
    };
    let mut expected = Vec::new();
    for row in 0..count {
        let encoded = (row as u64).wrapping_mul(0x123456789abcdef) & mask;
        let value = encoded.checked_add(offset).unwrap();
        expected.push(value);
        let bit = (row % per) * usize::from(width);
        let base = (1 + row / per) * 4096;
        for k in 0..usize::from(width) {
            if encoded & (1u64 << k) != 0 {
                bytes[base + (bit + k) / 8] |= 1 << ((bit + k) % 8);
            }
        }
    }
    (
        bytes,
        meta(1, pages as u32, count as u64, offset, mask + offset, 1),
        expected,
    )
}
#[test]
fn dc_native_scalar_unsigned_every_width_page_word_and_frame_crossing() {
    for width in 1..=64 {
        for offset in [0, if width < 63 { 1u64 << 63 } else { 0 }] {
            let count = 32768 / width as usize + 39;
            let (bytes, m, expected) = packed(width, offset, count);
            let mut scratch = NativeDataScratch::new();
            for (i, want) in expected.iter().enumerate() {
                assert_eq!(
                    scalar(bytes.as_slice(), &mut scratch, m, 64, i as u64).unwrap(),
                    *want,
                    "width={width} row={i}"
                );
            }
        }
    }
    for bits in [8, 32, 64] {
        let mut bytes = vec![0; 8192];
        let n = usize::from(bits) / 8;
        let value = if bits == 64 {
            u64::MAX
        } else {
            (1u64 << bits) - 1
        };
        bytes[4096..4096 + n].copy_from_slice(&value.to_le_bytes()[..n]);
        let mut scratch = NativeDataScratch::new();
        assert_eq!(
            scalar(
                bytes.as_slice(),
                &mut scratch,
                meta(1, 1, 1, 0, 0, 0),
                bits,
                0
            )
            .unwrap(),
            value
        );
        assert_eq!(
            scalar(
                bytes.as_slice(),
                &mut scratch,
                meta(INVALID_PAGE, 0, 1, value, value, 3),
                bits,
                0
            )
            .unwrap(),
            value
        );
    }
}
#[test]
fn dc_native_scalar_null_mask_and_corrupt_ranges_are_explicit() {
    let mut bytes = vec![0; 3 * 4096];
    bytes[4096] = 0b10000001;
    bytes[8192] = 1;
    let mut scratch = NativeDataScratch::new();
    let m = meta(1, 2, 32769, 0, 1, 2);
    for row in [0, 7, 32768] {
        assert_eq!(
            scalar(bytes.as_slice(), &mut scratch, m, 1, row).unwrap(),
            1
        );
    }
    assert_eq!(scalar(bytes.as_slice(), &mut scratch, m, 1, 1).unwrap(), 0);
    for bad in [
        meta(0, 1, 1, 0, 1, 1),
        meta(1, 0, 1, 0, 1, 1),
        meta(1, 1, 1, 2, 1, 1),
        meta(1, 1, 1, 0, 0, 1),
        meta(1, 1, 1, 0, 1, 4),
    ] {
        assert!(scalar(bytes.as_slice(), &mut scratch, bad, 64, 0).is_err());
    }
    assert!(scalar(bytes.as_slice(), &mut scratch, m, 1, m.values).is_err());
    let mut bad = meta(1, 1, 1, 0, 1, 1);
    bad.max[8] = 1;
    assert!(scalar(bytes.as_slice(), &mut scratch, bad, 64, 0).is_err());
}
fn locator(bytes: &[u8]) -> (Vec<u8>, NativeStringLocator) {
    let pages = bytes.len().div_ceil(4096);
    let mut source = vec![0; (pages + 1) * 4096];
    source[4096..4096 + bytes.len()].copy_from_slice(bytes);
    (
        source,
        NativeStringLocator {
            source: 0,
            compression: 0,
            bits: 8,
            reserved: [0; 5],
            page: 1,
            pages: pages as u32,
            values: bytes.len() as u64,
            min: 0,
            max: 0,
            start: 0,
            length: bytes.len() as u64,
        },
    )
}
#[test]
fn dc_native_logical_long_utf8_metadata_empty_and_late_errors() {
    let memory = CleanupMemory::new(100_000).unwrap();
    let floor = memory.used();
    let text = format!("{}é🙂\0{}", "a".repeat(4095), "b".repeat(100_000));
    let (bytes, l) = locator(text.as_bytes());
    {
        let source = NativeStringSource::new(bytes.as_slice(), l, &memory).unwrap();
        assert_eq!(
            key_stream_hash(
                &source,
                Span {
                    start: 0,
                    end: l.length
                },
                KeyEncoding::NativeUtf8,
                8,
                &memory
            )
            .unwrap(),
            key_stream_hash(
                text.as_bytes(),
                Span {
                    start: 0,
                    end: text.len() as u64
                },
                KeyEncoding::NativeUtf8,
                8,
                &memory
            )
            .unwrap()
        );
    }
    assert_eq!(memory.used(), floor);
    let empty = NativeStringLocator {
        page: INVALID_PAGE,
        pages: 0,
        values: 0,
        start: 0,
        length: 0,
        ..l
    };
    let source = NativeStringSource::new([].as_slice(), empty, &memory).unwrap();
    assert!(validate_logical_utf8(&source, &memory).is_ok());
    drop(source);
    let (mut bad, l) = locator(text.as_bytes());
    bad[4096 + text.len() - 1] = 0xff;
    let source = NativeStringSource::new(bad.as_slice(), l, &memory).unwrap();
    assert!(validate_logical_utf8(&source, &memory).is_err());
    drop(source);
    let json = br#"{"canonical_key":"p\u0061th","extra":{"x":[1,null]}}"#;
    let (bytes, l) = locator(json);
    let source = NativeStringSource::new(bytes.as_slice(), l, &memory).unwrap();
    let span = metadata_canonical_key(&source, &memory).unwrap().unwrap();
    assert_eq!(
        crate::storage::maintenance::inspection::validation::compare_native_json(
            b"path".as_slice(),
            Span { start: 0, end: 4 },
            &source,
            span,
            &memory
        )
        .unwrap(),
        std::cmp::Ordering::Equal
    );
    let (bytes, l) = locator(br#"{"canonical_key":"a","canonical_key":"b"}"#);
    let source = NativeStringSource::new(bytes.as_slice(), l, &memory).unwrap();
    assert!(metadata_canonical_key(&source, &memory).is_err());
    let small = CleanupMemory::new(64).unwrap();
    assert!(NativeStringSource::new(bytes.as_slice(), l, &small).is_err());
}
#[test]
fn dc_native_visibility_deleted_early_vector_and_implicit_tail() {
    let mut bytes = vec![1];
    bytes.extend(1u64.to_le_bytes());
    bytes.extend([1, 2, 1]);
    bytes.extend(u64::MAX.to_le_bytes());
    for i in 0..2048 {
        bytes.extend(if i == 4 { 42u64 } else { u64::MAX }.to_le_bytes());
    }
    let mut version = VersionCursor::new(bytes.as_slice(), 0, bytes.len() as u64).unwrap();
    for row in 0..4097 {
        assert_eq!(version.visible(row).unwrap(), row != 4);
    }
    bytes.truncate(20);
    let mut version = VersionCursor::new(bytes.as_slice(), 0, bytes.len() as u64).unwrap();
    assert!(version.visible(0).is_err());
}
#[test]
fn dc_native_scan_cancellation_precedes_any_source_read() {
    struct NoRead;
    impl ByteSource for NoRead {
        fn len(&self) -> u64 {
            0
        }
        fn read_at(&self, _: u64, _: &mut [u8]) -> Result<usize, ValidationIssue> {
            panic!("cancelled source must not read")
        }
    }
    let memory = CleanupMemory::new(100_000).unwrap();
    let mut emits = 0;
    assert_eq!(
        scan_native_selected43(
            &NoRead,
            &memory,
            &mut || Err(NativeUnknown::Source(ValidationIssue::Io(
                std::io::ErrorKind::Interrupted
            ))),
            &mut |_| {
                emits += 1;
                Ok(())
            }
        ),
        Err(NativeUnknown::Source(ValidationIssue::Io(
            std::io::ErrorKind::Interrupted
        )))
    );
    assert_eq!(emits, 0);
}
