use super::header;
use super::pending::Pending;
pub(super) fn parse<T>(
    block: &str,
    markers: (&str, &str),
    http: bool,
    finish: impl Fn(Pending, &str) -> Result<T, String>,
) -> Result<std::collections::BTreeMap<String, T>, String> {
    let mut entries = std::collections::BTreeMap::new();
    let mut pending = Pending::default();
    let mut flush = |pending: &mut Pending| {
        if let Some(name) = pending.name.take() {
            let value = finish(std::mem::take(pending), &name)?;
            entries.insert(name, value);
        }
        Ok::<(), String>(())
    };
    for line in block.lines() {
        let trimmed = line.trim();
        if header::skip(trimmed, markers.0, markers.1) {
            continue;
        }
        if let Some(name) = header::name(line, http) {
            flush(&mut pending)?;
            pending.name = Some(name.into());
        } else {
            pending.field(trimmed, http)?;
        }
    }
    flush(&mut pending)?;
    Ok(entries)
}
