use super::*;

#[cfg(debug_assertions)]
pub(super) mod stage;

#[test]
fn historical_backup_address_is_exact_and_lossless() {
    let name = format!(".replaced-{}-{}", "ab".repeat(32), u128::MAX);
    let address = BackupAddress::parse(name.as_bytes()).unwrap();
    assert_eq!(address.key(), [0xab; 32]);
    assert_eq!(address.name(), name.as_bytes());
    assert_eq!(address.canonical(), b"ab".repeat(32).as_slice());
}

#[test]
fn historical_backup_addresses_check_the_decimal_timestamp_boundary() {
    let key = "ab".repeat(32);
    for timestamp in ["0".to_owned(), u128::MAX.to_string()] {
        let name = format!(".replaced-{key}-{timestamp}");
        assert_eq!(
            BackupAddress::parse(name.as_bytes()).unwrap().name(),
            name.as_bytes()
        );
    }
    let overflow = format!(".replaced-{key}-340282366920938463463374607431768211456");
    assert!(
        BackupAddress::parse(overflow.as_bytes()).is_none(),
        "a timestamp one above the largest native value must be rejected"
    );
}

#[test]
fn backup_names_do_not_supply_origin_or_guess_other_formats() {
    let key = "ab".repeat(32);
    for name in [
        format!(".replaced-{key}-"),
        format!(".replaced-{key}-01"),
        format!(".replaced-{key}-+1"),
        format!(".replaced-{key}-{}0", u128::MAX),
        format!(".replaced-{key}-1/child"),
        format!(".replaced-{}-1", key.to_uppercase()),
        format!("{key}.bak"),
        format!(".replaced-{key}-1\0"),
    ] {
        assert!(BackupAddress::parse(name.as_bytes()).is_none(), "{name}");
    }
}

#[test]
fn backup_payload_digest_rejects_another_payload_of_the_same_size() {
    let id = crate::storage::layout::generation::managed_generation_id();
    let path = std::env::temp_dir().join(format!("backup-payload-{id}"));
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap();
    std::fs::write(&path, b"original").unwrap();
    let digest = Sha256::digest(b"original").into();
    assert!(verify_digest(&file, 8, digest, &|| false).is_ok());
    std::fs::write(&path, b"replaced").unwrap();
    let outcome = verify_digest(&file, 8, digest, &|| false);
    drop(file);
    std::fs::remove_file(path).unwrap();
    assert!(matches!(
        outcome,
        Err(FixedControlError::Invalid(FixedControlProblem::Changed))
    ));
}
