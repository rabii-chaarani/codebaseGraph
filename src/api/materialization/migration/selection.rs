use super::*;

pub(super) type Stamp = (String, [u8; 32], [u8; 32]);
pub(super) fn snapshot(inputs: &[SyntaxInput]) -> Vec<Stamp> {
    inputs
        .iter()
        .map(|file| {
            (
                file.path.clone(),
                Sha256::digest(file.source.as_bytes()).into(),
                file.fingerprint,
            )
        })
        .collect()
}
pub(super) fn validate(options: &MaterializeOptions, expected: &[Stamp]) -> Result<()> {
    crate::api::cancel::check().map_err(invalid)?;
    let current = build_request(options).map_err(invalid)?;
    if snapshot(&crate::scan::syntax::collect(&current)?) != expected {
        return Err(invalid(
            "syntax sources or selection changed during publication",
        ));
    }
    Ok(())
}
pub(super) fn preflight(dir: &Path, inputs: &[SyntaxInput]) -> Result<()> {
    let available = fs2::available_space(dir)?;
    let estimate = inputs.iter().fold(65536u64, |sum, file| {
        sum.saturating_add(8192)
            .saturating_add((file.source.len() as u64).saturating_mul(2))
    });
    reserve(available, estimate)
}
fn reserve(available: u64, required: u64) -> Result<()> {
    if available < required {
        return Err(NativeError::Io(std::io::ErrorKind::StorageFull.into()));
    }
    Ok(())
}
#[cfg(test)]
#[test]
fn preflight_never_credits_retirement() {
    assert!(
        matches!(reserve(1023,1024),Err(NativeError::Io(e)) if e.kind()==std::io::ErrorKind::StorageFull)
    );
    reserve(1024, 1024).unwrap();
}

pub(super) fn changes(
    snapshot: Option<&crate::api::SyntaxSnapshot>,
    current: &[Stamp],
) -> crate::protocol::ManifestDiff {
    let mut previous = std::collections::BTreeMap::new();
    if let Some(snapshot) = snapshot {
        for file in snapshot.indexed_files() {
            previous.insert(file.path.to_owned(), (file.source, file.fingerprint));
        }
    }
    let mut diff = crate::protocol::ManifestDiff::default();
    for (path, source, grammar) in current {
        let paths = match previous.remove(path) {
            None => &mut diff.added,
            Some(old) if old == (*source, *grammar) => &mut diff.unchanged,
            Some(_) => &mut diff.modified,
        };
        paths.push(path.clone());
    }
    diff.deleted = previous.into_keys().collect();
    diff
}
