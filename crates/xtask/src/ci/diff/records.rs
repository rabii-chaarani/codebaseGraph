mod header;
use super::{super::MAX_DIFF_OUTPUT, FAILED};

pub(in crate::ci) struct RawDiffEntry {
    pub(super) old_mode: String,
    pub(super) new_mode: String,
    pub(in crate::ci) path: String,
}

pub(in crate::ci) fn parse_raw_diff(bytes: &[u8]) -> Result<Vec<RawDiffEntry>, &'static str> {
    if bytes.len() > MAX_DIFF_OUTPUT {
        return Err(FAILED);
    }
    let mut fields = bytes.split(|byte| *byte == 0).peekable();
    let mut entries = Vec::new();
    while let Some(record) = fields.next() {
        if record.is_empty() && fields.peek().is_none() {
            break;
        }
        let (old_mode, new_mode, status) = header::parse(record)?;
        let path = fields
            .next()
            .filter(|path| !path.is_empty())
            .ok_or(FAILED)?;
        let path = std::str::from_utf8(path).map_err(|_| "changed-path-set")?;
        header::require_modified(status)?;
        entries.push(RawDiffEntry {
            old_mode: old_mode.into(),
            new_mode: new_mode.into(),
            path: path.into(),
        });
    }
    Ok(entries)
}
