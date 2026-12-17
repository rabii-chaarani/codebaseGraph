use super::*;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Deserialize, Serialize)]
struct TestRecord {
    key: u32,
    payload: String,
}

impl SpillRecord for TestRecord {
    type Key = u32;

    fn sort_key(&self) -> Self::Key {
        self.key
    }

    fn key_bytes(_key: &Self::Key) -> usize {
        std::mem::size_of::<u32>()
    }
}

#[test]
fn metrics_saturate_without_overflow_or_underflow() {
    let metrics = SpillMetrics::default();
    metrics.add_live(usize::MAX);
    metrics.add_live(1);
    assert_eq!(metrics.current_bytes(), usize::MAX);
    assert_eq!(metrics.snapshot().1, usize::MAX);
    metrics.release_live(usize::MAX);
    metrics.release_live(1);
    assert_eq!(metrics.current_bytes(), 0);
    metrics.add_written(u64::MAX);
    metrics.add_written(1);
    assert_eq!(metrics.snapshot().0, u64::MAX);
}

#[test]
fn metrics_preserve_concurrent_charges_and_written_totals() {
    let metrics = SpillMetrics::default();
    let ready = Arc::new(std::sync::Barrier::new(5));
    let release = Arc::new(std::sync::Barrier::new(5));
    let threads = (0..4)
        .map(|_| {
            let metrics = metrics.clone();
            let ready = ready.clone();
            let release = release.clone();
            std::thread::spawn(move || {
                let charge = metrics.charge(7);
                ready.wait();
                release.wait();
                drop(charge);
                for _ in 0..1_000 {
                    let _charge = metrics.charge(7);
                    metrics.add_written(3);
                }
            })
        })
        .collect::<Vec<_>>();
    ready.wait();
    let charged = metrics.current_bytes();
    release.wait();
    for thread in threads {
        thread.join().unwrap();
    }
    assert_eq!(charged, 28);
    assert_eq!(metrics.current_bytes(), 0);
    assert_eq!(metrics.snapshot(), (12_000, 28));
}

#[test]
fn metrics_track_aggregate_live_buffers_and_release_on_drop() {
    let root = temp_root("aggregate-hwm");
    let metrics = SpillMetrics::default();
    let mut left = SortedSpool::<TestRecord>::new(&root, "left", 8_192, metrics.clone()).unwrap();
    let mut right = SortedSpool::<TestRecord>::new(&root, "right", 8_192, metrics.clone()).unwrap();
    let record = |key| TestRecord {
        key,
        payload: "x".repeat(512),
    };

    left.push(&record(1)).unwrap();
    let after_left = metrics.current_bytes();
    let (_, left_high_water) = metrics.snapshot();
    assert!(after_left > 0);
    assert_eq!(left_high_water, after_left);

    right.push(&record(2)).unwrap();
    let after_both = metrics.current_bytes();
    let (_, aggregate_high_water) = metrics.snapshot();
    assert!(after_both > after_left);
    assert_eq!(aggregate_high_water, after_both);

    drop(left);
    assert!(metrics.current_bytes() < after_both);
    drop(right);
    assert_eq!(metrics.current_bytes(), 0);
}

#[test]
fn multi_level_merge_removes_consumed_runs_and_stays_heap_bounded() {
    let root = temp_root("merge-cleanup");
    let metrics = SpillMetrics::default();
    let chunk_limit = 4_096;
    let mut spool =
        SortedSpool::<TestRecord>::new(&root, "records", chunk_limit, metrics.clone()).unwrap();
    for key in (0..2_048).rev() {
        spool
            .push(&TestRecord {
                key,
                payload: "payload".repeat(12),
            })
            .unwrap();
    }

    let mut stream = spool.finish().unwrap();
    let surviving_runs = run_file_count(&root);
    assert!(surviving_runs > 0);
    assert!(surviving_runs <= MAX_MERGE_FAN_IN);

    let mut keys = Vec::new();
    while let Some(record) = stream.next().unwrap() {
        keys.push(record.key);
    }
    assert_eq!(keys, (0..2_048).collect::<Vec<_>>());
    assert_eq!(run_file_count(&root), 0);
    assert_eq!(metrics.current_bytes(), 0);
    let (_, high_water) = metrics.snapshot();
    assert!(high_water > 0);
    assert!(high_water <= chunk_limit.saturating_mul(MAX_MERGE_FAN_IN));
}

#[test]
fn jumbo_records_merge_across_multiple_levels_without_a_budget() {
    let root = temp_root("jumbo-merge");
    let metrics = SpillMetrics::default();
    let mut spool = SortedSpool::<TestRecord>::new(&root, "jumbo", 64, metrics.clone()).unwrap();
    let count = (MAX_MERGE_FAN_IN * MAX_MERGE_FAN_IN + 3) as u32;
    for key in (0..count).rev() {
        spool
            .push(&TestRecord {
                key,
                payload: "jumbo".repeat(80),
            })
            .unwrap();
    }
    assert_eq!(run_file_count(&root), count as usize);
    let mut stream = spool.finish().unwrap();
    assert!(run_file_count(&root) <= MAX_MERGE_FAN_IN);
    for key in 0..count {
        let record = stream.next().unwrap().unwrap();
        assert_eq!(record.key, key);
        assert_eq!(record.payload, "jumbo".repeat(80));
    }
    assert!(stream.next().unwrap().is_none());
    assert_eq!(run_file_count(&root), 0);
    assert_eq!(metrics.current_bytes(), 0);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn mixed_small_and_jumbo_records_keep_sorted_values() {
    let root = temp_root("mixed-jumbo");
    let mut spool =
        SortedSpool::<TestRecord>::new(&root, "mixed", 256, SpillMetrics::default()).unwrap();
    for key in (0..75).rev() {
        spool
            .push(&TestRecord {
                key,
                payload: if key % 3 == 0 {
                    "large".repeat(400)
                } else {
                    "small".into()
                },
            })
            .unwrap();
    }
    let mut stream = spool.finish().unwrap();
    for key in 0..75 {
        let row = stream.next().unwrap().unwrap();
        assert_eq!(row.key, key);
        assert_eq!(
            row.payload,
            if key % 3 == 0 {
                "large".repeat(400)
            } else {
                "small".into()
            }
        );
    }
    assert!(stream.next().unwrap().is_none());
    assert_eq!(run_file_count(&root), 0);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn dropping_final_stream_removes_owned_run_files() {
    let root = temp_root("drop-cleanup");
    let metrics = SpillMetrics::default();
    let mut spool = SortedSpool::<TestRecord>::new(&root, "records", 4_096, metrics).unwrap();
    for key in 0..64 {
        spool
            .push(&TestRecord {
                key,
                payload: "drop".repeat(24),
            })
            .unwrap();
    }

    let stream = spool.finish().unwrap();
    assert!(run_file_count(&root) > 0);
    drop(stream);
    assert_eq!(run_file_count(&root), 0);
}

fn run_file_count(root: &Path) -> usize {
    fs::read_dir(root)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .path()
                .extension()
                .is_some_and(|extension| extension == "bin")
        })
        .count()
}

fn temp_root(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "codebase_graph_spill_{name}_{}_{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&root).unwrap();
    root
}
#[test]
fn written_bytes_include_the_prefix_for_each_record() {
    let metrics = SpillMetrics::default();
    accounting::record_written(&metrics, 0);
    accounting::record_written(&metrics, 7);
    assert_eq!(metrics.snapshot(), (15, 0));
}
#[test]
fn spill_buffer_charges_reject_size_overflow() {
    assert!(buffer::allocation::<TestRecord>(usize::MAX, &1).is_err());
    assert!(buffer::allocation::<TestRecord>(10, &1).unwrap() > 10 + LENGTH_PREFIX_BYTES);
}
#[test]
fn record_codec_preserves_little_endian_prefix_and_body() {
    let mut out = Vec::new();
    let metrics = SpillMetrics::default();
    codec::write_encoded(&mut out, b"abc", &metrics).unwrap();
    assert_eq!(&out, b"\x03\x00\x00\x00abc");
    assert_eq!(metrics.snapshot().0, 7);
}
#[test]
fn equal_keys_pop_in_reader_order() {
    let item = |reader_index| HeapItem::<TestRecord> {
        key: 1,
        reader_index,
        encoded: vec![],
        record: TestRecord {
            key: 1,
            payload: String::new(),
        },
        accounted_bytes: 0,
    };
    let mut heap = BinaryHeap::from([item(2), item(0), item(1)]);
    assert_eq!(heap.pop().unwrap().reader_index, 0);
    assert_eq!(
        merge::heap_item_bytes::<TestRecord>(&1, &[1, 2]).unwrap(),
        std::mem::size_of::<HeapItem<TestRecord>>() + 8
    );
}
#[test]
fn failed_stream_start_releases_memory_and_preserves_inputs() {
    let root = temp_root("open-error");
    fs::create_dir_all(&root).unwrap();
    let path = root.join("a");
    let metrics = SpillMetrics::default();
    let mut writer = RecordFileWriter::create(&path, metrics.clone()).unwrap();
    writer
        .push(&TestRecord {
            key: 1,
            payload: String::new(),
        })
        .unwrap();
    writer.finish().unwrap();
    let runs = [
        RunDescriptor { path: path.clone() },
        RunDescriptor {
            path: root.join("missing"),
        },
    ];
    assert!(SortedStream::<TestRecord>::open(&runs, metrics.clone(), true).is_err());
    assert_eq!(metrics.current_bytes(), 0);
    assert!(path.exists());
    fs::remove_dir_all(root).unwrap();
}
