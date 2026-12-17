use super::FAILED;
use crate::ci::is_full_sha;

pub(super) fn parse(record: &[u8]) -> Result<(&str, &str, &str), &'static str> {
    let text = std::str::from_utf8(record).map_err(|_| FAILED)?;
    let fields: Vec<_> = text.split_ascii_whitespace().collect();
    let [old, new, base, head, status] = fields.as_slice() else {
        return Err(FAILED);
    };
    let mode = old.strip_prefix(':').ok_or(FAILED)?;
    if mode.len() != 6
        || !mode.bytes().all(|byte| matches!(byte, b'0'..=b'7'))
        || !is_full_sha(base)
        || !is_full_sha(head)
    {
        return Err(FAILED);
    }
    Ok((mode, new, status))
}

pub(super) fn require_modified(status: &str) -> Result<(), &'static str> {
    match status {
        "M" => Ok(()),
        "A" | "D" | "R" | "C" | "T" | "U" | "X" | "B" => Err("changed-path-set"),
        _ => Err(FAILED),
    }
}
