use super::*;
#[test]
fn dc_backup_restore_prefix_rejects_foreign_tail_and_only_stage4_recovers_truncation() {
    let prefix = Some(RetainedAssociationPrefix {
        len: 4096,
        digest: [7; 32],
    });
    assert_eq!(retained_prefix_len(None, 1, 0).unwrap(), None);
    assert!(retained_prefix_len(None, 4, 1).is_err());
    for stage in 1..=4 {
        assert_eq!(
            retained_prefix_len(prefix, stage, 4096).unwrap(),
            Some(4096)
        );
        assert!(retained_prefix_len(prefix, stage, 4097).is_err());
        assert!(retained_prefix_len(prefix, stage, 4095).is_err());
        if stage < 4 {
            assert!(retained_prefix_len(prefix, stage, 0).is_err());
        }
    }
    assert_eq!(retained_prefix_len(prefix, 4, 0).unwrap(), None);
}
#[test]
fn dc_backup_restore_control_preserves_sealed_prefix_and_legacy_zero_fields() {
    let mut nonce = [0; 16];
    getrandom::fill(&mut nonce).unwrap();
    let path = std::env::temp_dir().join(format!(
        "dc-backup-prefix-{:032x}",
        u128::from_le_bytes(nonce)
    ));
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap();
    let stamp = FixedFileStamp::capture(&file, FixedControlKind::File).unwrap();
    let id = stamp.identity();
    let address = format!(".replaced-{}-1", "a".repeat(64));
    let mut name = [0; 128];
    name[..address.len()].copy_from_slice(address.as_bytes());
    let mut control = RestoreControl {
        cursor: [0; SAVED_CURSOR_BYTES],
        record: BackupRestoreRecord {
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
        },
        database: stamp,
        manifest: stamp,
        association: [5; 32],
        epoch: 7,
        source_receipt: None,
        prefix: None,
    };
    assert_eq!(
        RestoreControl::decode(&control.encode()).unwrap().prefix,
        None
    );
    control.prefix = Some(RetainedAssociationPrefix {
        len: 6144,
        digest: [6; 32],
    });
    let encoded = control.encode();
    assert_eq!(
        RestoreControl::decode(&encoded).unwrap().prefix,
        control.prefix
    );
    assert!(encoded[1960..2016].iter().all(|byte| *byte == 0));
    let mut zero_len = encoded;
    zero_len[1920..1928].fill(0);
    let digest = Sha256::digest(&zero_len[..2016]);
    zero_len[2016..].copy_from_slice(&digest);
    assert!(RestoreControl::decode(&zero_len).is_err());
    let mut foreign_reserved = encoded;
    foreign_reserved[1960] = 1;
    let digest = Sha256::digest(&foreign_reserved[..2016]);
    foreign_reserved[2016..].copy_from_slice(&digest);
    assert!(RestoreControl::decode(&foreign_reserved).is_err());
    let mut corrupt = encoded;
    corrupt[1928] ^= 1;
    assert!(RestoreControl::decode(&corrupt).is_err());
    control.source_receipt = Some(stamp);
    let mut missing_receipt_flag = control.encode();
    missing_receipt_flag[1832] = 0;
    let digest = Sha256::digest(&missing_receipt_flag[..2016]);
    missing_receipt_flag[2016..].copy_from_slice(&digest);
    assert!(RestoreControl::decode(&missing_receipt_flag).is_err());
    drop(file);
    std::fs::remove_file(path).unwrap();
}
