use super::*;
use std::cell::Cell;

#[test]
fn dc_native_selected_emits_supported_rows_and_honors_row_cancellation() {
    let bytes = source();
    let source = bytes.as_slice();
    let memory = CleanupMemory::new(1024 * 1024).unwrap();
    let floor = memory.used();
    let checks = Cell::new(0);
    let emitted_at = Cell::new(None);
    let rows = scan_native_selected43(
        source,
        &memory,
        &mut || {
            checks.set(checks.get() + 1);
            Ok(())
        },
        &mut |row| {
            assert_eq!(
                (row.table, row.ordinal),
                (NativeSelectedTable::Contains, 42)
            );
            assert!(emitted_at.replace(Some(checks.get())).is_none());
            for (field, expected) in row.fields.iter().zip(SUPPORTED) {
                let logical = NativeStringSource::new(source, field.unwrap(), &memory)?;
                let mut actual = vec![0; logical.len() as usize];
                let n = logical.read_at(0, &mut actual)?;
                assert_eq!(n, expected.len());
                assert_eq!(actual, expected);
            }
            let span = row.canonical_key.unwrap();
            assert_eq!(
                &SUPPORTED[4][span.start as usize..span.end as usize],
                br#""linked""#
            );
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(rows, 1);
    assert_eq!(memory.used(), floor);
    let before_row = emitted_at.get().unwrap();
    assert!(checks.get() > before_row);

    checks.set(0);
    let cancelled = scan_native_selected43(
        source,
        &memory,
        &mut || {
            checks.set(checks.get() + 1);
            if checks.get() == before_row {
                return Err(NativeUnknown::Cancelled);
            }
            Ok(())
        },
        &mut |_| panic!("emitted a cancelled row"),
    );
    assert_eq!(cancelled, Err(NativeUnknown::Cancelled));
    assert_eq!(memory.used(), floor);
}

const SUPPORTED: [&[u8]; 5] = [
    b"contains",
    b"repository_source_root",
    b"repository",
    b"source",
    br#"{"canonical_key":"linked"}"#,
];

const FILTERED: [&[u8]; 5] = [b"ignored", b"other", b"", b"", &[0xff]];

fn source() -> Vec<u8> {
    let catalog = catalog_with_tables(&[
        ("Repository", ["id", "label", "kind", "path", "metadata"]),
        ("SourceRoot", ["id", "label", "kind", "path", "metadata"]),
        ("File", ["id", "kind", "path", "content_hash", "metadata"]),
        (
            "Contains",
            ["id", "kind", "source_id", "target_id", "metadata"],
        ),
    ]);
    let mut frames = Frames::default();
    put64(&mut frames.metadata, PROFILE_TABLES as u64);
    for id in 0..PROFILE_TABLES as u64 {
        put64(&mut frames.metadata, id);
        if id == 3 {
            put64(&mut frames.metadata, 2);
            frames.group(0, 42, SUPPORTED);
            frames.group(1, 43, FILTERED);
        } else {
            put64(&mut frames.metadata, 0);
        }
        put64(&mut frames.metadata, 0);
        put64(&mut frames.metadata, 0);
        put64(&mut frames.metadata, 0);
    }
    frames.archive(&catalog)
}

#[derive(Default)]
struct Frames {
    metadata: Vec<u8>,
    data: Vec<u8>,
    page_offsets: Vec<usize>,
}

impl Frames {
    fn group(&mut self, group: u64, row: u64, fields: [&[u8]; 5]) {
        put64(&mut self.metadata, group);
        self.metadata.extend([1, 0, 1]);
        put64(&mut self.metadata, 5);
        for (slot, field) in fields.iter().enumerate() {
            self.column(slot, field);
        }
        put64(&mut self.metadata, row);
        self.metadata.push(0);
    }

    fn column(&mut self, slot: usize, field: &[u8]) {
        let start = self.data.len() as u64;
        self.data.extend_from_slice(field);
        let end = self.data.len() as u64;
        self.metadata.push(1);
        put64(&mut self.metadata, 1);
        self.metadata
            .extend(if slot == 4 { [60, 21, 0] } else { [50, 20, 0] });
        metadata_descriptor(&mut self.metadata, 1, 0);
        self.metadata.extend([1, 0]);
        constant(&mut self.metadata, (28, 7), 0);
        constant(&mut self.metadata, (27, 6), start);
        self.metadata.extend([30, 9, 0]);
        self.page_offsets.push(self.metadata.len());
        put32(&mut self.metadata, 0);
        put32(&mut self.metadata, 1);
        put64(&mut self.metadata, end);
        self.metadata.extend([0; 32]);
        self.metadata.extend([0, 1, 0]);
    }

    fn archive(mut self, catalog: &[u8]) -> Vec<u8> {
        let data_page = (1
            + (catalog.len() as u64).div_ceil(PAGE_BYTES)
            + (self.metadata.len() as u64).div_ceil(PAGE_BYTES)) as u32;
        for at in self.page_offsets {
            self.metadata[at..at + 4].copy_from_slice(&data_page.to_le_bytes());
        }
        let mut file = wrap_catalog(catalog, &self.metadata);
        assert_eq!(file.len() as u64, u64::from(data_page) * PAGE_BYTES);
        assert!(self.data.len() < PAGE_BYTES as usize);
        file[45..49].copy_from_slice(&(data_page + 1).to_le_bytes());
        self.data.resize(PAGE_BYTES as usize, 0);
        file.extend(self.data);
        file
    }
}

fn constant(bytes: &mut Vec<u8>, datatype: (u8, u8), value: u64) {
    bytes.extend([datatype.0, datatype.1, 0]);
    let frame = bytes.len();
    metadata_descriptor(bytes, 1, 3);
    bytes[frame + 16..frame + 24].copy_from_slice(&value.to_le_bytes());
    bytes[frame + 32..frame + 40].copy_from_slice(&value.to_le_bytes());
    bytes.extend([1, 0]);
}
