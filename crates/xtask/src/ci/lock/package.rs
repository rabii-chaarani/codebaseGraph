use super::{super::toml::parse_quoted, LockPackage};

pub(super) fn record(
    package: &mut LockPackage,
    key: &str,
    value: &str,
    start: usize,
) -> Result<(), ()> {
    if !package.keys_seen.insert(key.to_owned()) {
        package.duplicate_key = true;
        if matches!(key, "name" | "version" | "source") {
            return Err(());
        }
    }
    match key {
        "name" => package.name = Some(parse_quoted(value, start)?.0),
        "version" => package.version = Some(parse_quoted(value, start)?),
        "source" => package.source_seen = true,
        "checksum" => package.checksum_seen = true,
        _ => {}
    }
    Ok(())
}
