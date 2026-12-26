use super::*;
pub(super) fn copy_source_metadata(statement: &str) -> Option<(String, u64)> {
    let source = statement.split_once(" FROM ")?.1.trim_start();
    let quote = source.chars().next()?;
    if quote != '\"' && quote != '\'' {
        return None;
    }

    quoted::parse(&source[quote.len_utf8()..], quote)
}
