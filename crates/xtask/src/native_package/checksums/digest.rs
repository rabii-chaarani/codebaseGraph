use std::collections::BTreeMap;
pub(in crate::native_package) fn parse(text: &str) -> Result<BTreeMap<String, String>, String> {
    let mut checksums = BTreeMap::new();
    for line in text.lines() {
        let Some((digest, name)) = line.split_once("  ") else {
            return Err(format!("invalid checksums.txt line: {line:?}"));
        };
        if digest.len() != 64
            || !digest.bytes().all(|byte| byte.is_ascii_hexdigit())
            || name.bytes().any(|byte| byte.is_ascii_whitespace())
            || checksums
                .insert(name.to_string(), digest.to_ascii_lowercase())
                .is_some()
        {
            return Err(format!("invalid checksums.txt line: {line:?}"));
        }
    }
    Ok(checksums)
}
