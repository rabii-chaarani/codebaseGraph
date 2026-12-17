use super::*;
pub(in crate::search_index) fn tokenize(
    text: &str,
    mut emit: impl FnMut(String) -> Result<(), NativeError>,
) -> Result<(), NativeError> {
    let mut term = String::new();
    for character in text.chars() {
        if character.is_alphanumeric() || character == '_' {
            for lowercase in character.to_lowercase() {
                if term.len().saturating_add(lowercase.len_utf8()) <= MAX_TERM_BYTES {
                    term.push(lowercase);
                }
            }
        } else if !term.is_empty() {
            emit(std::mem::take(&mut term))?;
        }
    }
    if !term.is_empty() {
        emit(term)?;
    }
    Ok(())
}
