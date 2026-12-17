use super::*;
pub(super) fn read_error_tail(path: &Path) -> Result<String, std::io::Error> {
    read_error_tail_from(&mut fs::File::open(path)?)
}

pub(super) fn read_error_tail_from(
    file: &mut (impl Read + Seek),
) -> Result<String, std::io::Error> {
    let len = file.seek(SeekFrom::End(0))?;
    let start = len.saturating_sub(MAX_CHILD_ERROR_BYTES as u64);
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::with_capacity((len - start) as usize);
    file.take(MAX_CHILD_ERROR_BYTES as u64)
        .read_to_end(&mut bytes)?;
    let decoded = String::from_utf8_lossy(&bytes);
    let marker = "[stderr truncated] ";
    let truncated = start > 0 || decoded.len() > MAX_CHILD_ERROR_BYTES;
    let budget = MAX_CHILD_ERROR_BYTES - if truncated { marker.len() } else { 0 };
    let tail = truncate_utf8_tail(decoded.trim(), budget);
    Ok(if truncated {
        format!("{marker}{tail}")
    } else {
        tail.to_string()
    })
}
