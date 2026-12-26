use super::*;
#[test]
fn backup_restore_record_preserves_exact_identities_and_rejects_foreign_addresses() {
    let path = crate::test_paths::unique_temp_dir("dc-backup-codec");
    std::fs::create_dir(&path).unwrap();
    let file = std::fs::File::create(path.join("partition.json")).unwrap();
    let stamp = crate::storage::locks::FixedFileStamp::capture(
        &file,
        crate::storage::locks::FixedControlKind::File,
    )
    .unwrap();
    let record = BackupRestoreRecord::fixture(stamp);
    assert_eq!(
        BackupRestoreRecord::decode(&record.encode()).unwrap(),
        record
    );
    for stage in [0, 5, 255] {
        let mut invalid = record;
        invalid.stage = stage;
        assert!(BackupRestoreRecord::decode(&invalid.encode()).is_err());
    }
    let mut foreign = record;
    foreign.name[0] = b'x';
    assert!(BackupRestoreRecord::decode(&foreign.encode()).is_err());
    let mut zero_operation = record;
    zero_operation.operation = [0; 32];
    assert!(BackupRestoreRecord::decode(&zero_operation.encode()).is_err());
    drop(file);
    std::fs::remove_dir_all(path).unwrap();
}

impl BackupRestoreRecord {
    pub(crate) fn fixture(stamp: crate::storage::locks::FixedFileStamp) -> Self {
        let id = stamp.identity();
        let mut name = [0; 128];
        let address = format!(".replaced-{}-1", "a".repeat(64));
        name[..address.len()].copy_from_slice(address.as_bytes());
        Self {
            stage: 1,
            source_epoch: 7,
            root: id,
            shard: id,
            source: id,
            payload: stamp,
            digest: [3; 32],
            destination: id,
            operation: [4; 32],
            name,
            name_len: address.len() as u8,
        }
    }
}
