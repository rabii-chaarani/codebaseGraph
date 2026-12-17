mod calendar;
mod heading;
mod history;
mod notes;
pub(super) use calendar::valid_date;
use history::headers;
pub(crate) use notes::release_notes;

pub(super) fn changelog_transition(
    base: &[u8],
    head: &[u8],
    old_version: &str,
    new_version: &str,
) -> Result<(), ()> {
    let base = std::str::from_utf8(base).map_err(|_| ())?;
    let head = std::str::from_utf8(head).map_err(|_| ())?;
    let base_headers = headers(base);
    let head_headers = headers(head);
    if base_headers.is_empty() || head_headers.len() < 2 {
        return Err(());
    }
    let (base_start, _) = base_headers[0];
    let (head_start, _) = head_headers[0];
    let new_heading = &head[head_start..head_headers[0].1];
    let old_heading = &base[base_start..base_headers[0].1];
    let (new, comparison) = heading::parse(new_heading)?;
    let (old, _) = heading::parse(old_heading)?;
    if base[..base_start] != head[..head_start]
        || (new, old) != (new_version, old_version)
        || comparison != format!("v{old_version}...v{new_version}")
    {
        return Err(());
    }
    history::verify(head, &head_headers, &base[base_start..], new_version)
}
