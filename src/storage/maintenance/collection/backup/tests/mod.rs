use super::*;
#[test]
fn historical_backup_address_is_exact_and_lossless() {
    let name = format!(".replaced-{}-{}", "ab".repeat(32), u128::MAX);
    let address = BackupAddress::parse(name.as_bytes()).unwrap();
    assert_eq!(address.key(), [0xab; 32]);
    assert_eq!(address.name(), name.as_bytes());
    assert_eq!(address.canonical(), b"ab".repeat(32).as_slice());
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
