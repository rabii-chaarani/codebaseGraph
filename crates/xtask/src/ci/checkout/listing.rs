use super::Tracked;
use crate::ci::is_full_sha;

pub(in crate::ci) fn parse_tree(bytes: &[u8]) -> Result<Tracked, String> {
    let mut tracked = Tracked::new();
    for record in bytes.split(|byte| *byte == 0).filter(|row| !row.is_empty()) {
        let (entry, path) = std::str::from_utf8(record)
            .ok()
            .and_then(|record| record.split_once('\t'))
            .ok_or_else(|| "tracked source tree listing is invalid".to_string())?;
        let fields: Vec<_> = entry.split_ascii_whitespace().collect();
        if !valid(&fields)
            || tracked
                .insert(
                    path.to_owned(),
                    (fields[0].to_owned(), fields[2].to_owned()),
                )
                .is_some()
        {
            return Err(format!("tracked source tree entry is malformed: {path}"));
        }
    }
    Ok(tracked)
}

fn valid(fields: &[&str]) -> bool {
    fields.len() == 3
        && is_full_sha(fields[2])
        && matches!(fields[0], "100644" | "100755" | "120000" | "160000")
}
