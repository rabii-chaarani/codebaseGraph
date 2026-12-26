use super::*;

pub(super) fn check(spelling: &str, prefix_len: usize) -> Result<(), NativeError> {
    // fs::canonicalize returns these ordinary Windows filesystem
    // namespaces. Preserve them exactly; removing the prefix changes
    // length/parsing semantics. Reject tails native lexical cleanup
    // would reinterpret, including '/' (literal in verbatim paths).
    let tail = &spelling[prefix_len..];
    if spelling.contains('/')
        || !tail.starts_with('\\')
        || tail[1..]
            .split('\\')
            .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return Err(NativeError::InvalidInput(
            "database_path_verbatim_normalization_unsupported".into(),
        ));
    }
    Ok(())
}
