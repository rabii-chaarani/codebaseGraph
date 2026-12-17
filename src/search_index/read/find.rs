use super::*;
pub(super) fn find_lexicon_entries(
    database_path: &Path,
    query_terms: &BTreeSet<String>,
) -> Result<BTreeMap<String, crate::search_index::model::LexiconEntry>, NativeError> {
    let mut reader = BufReader::new(File::open(sidecar_path(database_path, LEXICON_SUFFIX))?);
    read_magic(&mut reader, LEXICON_MAGIC)?;
    let mut found = BTreeMap::new();
    let last_query = query_terms
        .iter()
        .next_back()
        .map(String::as_str)
        .unwrap_or("");
    while let Some(entry) = read_lexicon_entry(&mut reader, MAX_TERM_BYTES)? {
        if query_terms.contains(&entry.term) {
            found.insert(entry.term.clone(), entry);
        } else if entry.term.as_str() > last_query {
            break;
        }
    }
    Ok(found)
}
