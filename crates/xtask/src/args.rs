use std::collections::BTreeMap;
use std::collections::BTreeSet;

pub(crate) fn parse_options(
    args: &[String],
    allowed: &[&str],
) -> Result<BTreeMap<String, String>, String> {
    let allowed: BTreeSet<&str> = allowed.iter().copied().collect();
    let mut options = BTreeMap::new();
    let mut index = 0;
    while index < args.len() {
        let flag = args[index].as_str();
        if !allowed.contains(flag) {
            return Err(format!("unknown option: {flag}"));
        }
        index += 1;
        let value = args
            .get(index)
            .ok_or_else(|| format!("{flag} requires a value"))?;
        if options.insert(flag.to_string(), value.clone()).is_some() {
            return Err(format!("duplicate option: {flag}"));
        }
        index += 1;
    }
    Ok(options)
}

pub(crate) fn required_option<'a>(
    options: &'a BTreeMap<String, String>,
    flag: &str,
) -> Result<&'a str, String> {
    options
        .get(flag)
        .map(String::as_str)
        .ok_or_else(|| format!("missing required option: {flag}"))
}

pub(crate) fn validate_commit_sha(value: &str) -> Result<(), String> {
    if value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        Ok(())
    } else {
        Err(format!(
            "commit SHA must be 40 hexadecimal characters, got {value:?}"
        ))
    }
}
