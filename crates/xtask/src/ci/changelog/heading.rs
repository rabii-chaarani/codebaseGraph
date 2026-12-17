use super::{super::parse_version, valid_date};
pub(super) fn parse(heading: &str) -> Result<(&str, &str), ()> {
    let line = heading.lines().next().ok_or(())?;
    let (version, suffix) = line
        .strip_prefix("## [")
        .and_then(|value| value.split_once("]("))
        .ok_or(())?;
    let (url, date) = suffix.split_once(") (").ok_or(())?;

    let comparison = url
        .strip_prefix("https://github.com/rabii-chaarani/codebaseGraph/compare/")
        .ok_or(())?;
    if !valid_date(date.strip_suffix(')').ok_or(())?) {
        return Err(());
    }
    parse_version(version).ok_or(())?;
    Ok((version, comparison))
}
