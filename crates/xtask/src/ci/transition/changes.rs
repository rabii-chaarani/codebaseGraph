use super::{
    super::{recognize_lock, recognize_manifest, recognize_toml, Span, TomlTarget},
    masked_equal, Change, Files,
};
type Fields = Vec<(String, Span)>;

pub(super) fn collect(base: &Files, head: &Files) -> Result<Vec<Change>, ()> {
    let mut versions = Vec::new();
    for (path, target, expected) in [
        ("Cargo.toml", TomlTarget::Package, "codebase-graph"),
        ("crates/k-wiki/Cargo.toml", TomlTarget::Wiki, "k-wiki"),
        ("crates/xtask/Cargo.toml", TomlTarget::Package, "xtask"),
    ] {
        versions.extend(compare(&base[path], &head[path], |bytes| {
            recognize_toml(bytes, target, expected)
        })?);
    }
    let path = ".release-please-manifest.json";
    versions.extend(compare(&base[path], &head[path], |bytes| {
        recognize_manifest(bytes).map(|field| vec![field])
    })?);
    versions.extend(compare(
        &base["Cargo.lock"],
        &head["Cargo.lock"],
        recognize_lock,
    )?);
    Ok(versions)
}

fn compare(
    base: &[u8],
    head: &[u8],
    parse: impl Fn(&[u8]) -> Result<Fields, ()>,
) -> Result<Vec<Change>, ()> {
    let old = parse(base)?;
    let new = parse(head)?;
    let old_spans: Vec<_> = old.iter().map(|item| item.1).collect();
    let new_spans: Vec<_> = new.iter().map(|item| item.1).collect();
    if !masked_equal(base, &old_spans, head, &new_spans) {
        return Err(());
    }
    Ok(old
        .into_iter()
        .zip(new)
        .map(|(old, new)| (old.0, new.0))
        .collect())
}
