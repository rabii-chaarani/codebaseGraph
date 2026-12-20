use super::*;

pub(in crate::search_index) fn read_term_bytes(
    reader: &mut impl Read,
    length: usize,
    limit: usize,
    source: &str,
) -> Result<Vec<u8>, NativeError> {
    if length > limit {
        return Err(NativeError::InvalidInput(format!(
            "search {source} term exceeds limit: {length} > {limit}"
        )));
    }
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(length).map_err(|error| {
        NativeError::Io(io::Error::other(format!(
            "search {source} allocation failed: {error}"
        )))
    })?;
    bytes.resize(length, 0);
    reader.read_exact(&mut bytes)?;
    Ok(bytes)
}

#[test]
fn limit_is_checked_before_consuming_any_input() {
    let mut bytes = &b"abc"[..];
    assert!(read_term_bytes(&mut bytes, 3, 2, "lexicon").is_err());
    assert_eq!(
        read_term_bytes(&mut bytes, 3, 3, "lexicon").unwrap(),
        b"abc"
    );
    assert!(read_term_bytes(&mut bytes, 1, 3, "occurrence").is_err());
}
