use super::*;

#[derive(Serialize, serde::Deserialize)]
struct Row(u32);
impl SpillRecord for Row {
    type Key = u32;
    fn sort_key(&self) -> u32 {
        self.0
    }
    fn key_bytes(_: &u32) -> usize {
        4
    }
}

fn fixture(root: &Path) -> SortedStream<Row> {
    let mut spool = SortedSpool::new(root, "owned", 1, SpillMetrics::default()).unwrap();
    for n in 1..=3 {
        spool.push(&Row(n)).unwrap();
    }
    spool.finish().unwrap()
}

#[test]
fn final_merge_retires_only_consumed_files() {
    let root = crate::test_paths::unique_temp_dir("retire-on-eof");
    let mut rows = fixture(&root);
    assert_eq!(rows.next().unwrap().unwrap().0, 1);
    assert_eq!(fs::read_dir(&root).unwrap().count(), 3);
    assert_eq!(rows.next().unwrap().unwrap().0, 2);
    assert_eq!(fs::read_dir(&root).unwrap().count(), 2);
    assert_eq!(rows.next().unwrap().unwrap().0, 3);
    assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
    assert!(rows.next().unwrap().is_none());
    fs::remove_dir(root).unwrap();
}

#[test]
fn abandoned_merge_preserves_replacement() {
    let root = crate::test_paths::unique_temp_dir("retire-replaced");
    let rows = fixture(&root);
    let path = fs::read_dir(&root).unwrap().next().unwrap().unwrap().path();
    fs::rename(&path, root.join("moved")).unwrap();
    fs::write(&path, b"foreign").unwrap();
    drop(rows);
    assert_eq!(fs::read(path).unwrap(), b"foreign");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn partial_prefix_is_an_error_and_does_not_retire_the_input() {
    let root = crate::test_paths::unique_temp_dir("retire-partial");
    fs::create_dir_all(&root).unwrap();
    let path = root.join("truncated");
    fs::write(&path, [1, 0, 0, 0, b'1', 1]).unwrap();
    let runs = [RunDescriptor { path: path.clone() }];
    let mut rows = SortedStream::<Row>::open(&runs, SpillMetrics::default(), true).unwrap();
    assert_eq!(rows.next().unwrap().unwrap().0, 1);
    assert!(
        matches!(rows.next(), Err(NativeError::Io(e)) if e.kind() == io::ErrorKind::UnexpectedEof)
    );
    assert!(path.exists());
    drop(rows);
    fs::remove_dir(root).unwrap();
}

#[test]
fn intermediate_inputs_survive_exhaustion_and_drop() {
    let root = crate::test_paths::unique_temp_dir("retire-intermediate");
    fs::create_dir_all(&root).unwrap();
    let path = root.join("intermediate");
    fs::write(&path, [1, 0, 0, 0, b'1']).unwrap();
    let runs = [RunDescriptor { path: path.clone() }];
    let mut rows = SortedStream::<Row>::open(&runs, SpillMetrics::default(), false).unwrap();
    assert_eq!(rows.next().unwrap().unwrap().0, 1);
    assert!(rows.next().unwrap().is_none());
    drop(rows);
    assert!(path.exists());
    fs::remove_dir_all(root).unwrap();
}
