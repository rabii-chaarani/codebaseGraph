pub(in crate::macos) fn parse_dependencies(
    text: &str,
    dylib_id: Option<&str>,
) -> Result<Vec<String>, String> {
    let mut lines = text.lines();
    let header = lines
        .next()
        .ok_or_else(|| "otool -L returned no header".to_string())?;
    if header.trim().is_empty() {
        return Err("otool -L returned an empty header".into());
    }
    let mut dependencies = Vec::new();
    let mut self_entries = 0;
    for line in lines.map(str::trim).filter(|line| !line.is_empty()) {
        let dependency = name(line)?;
        if dylib_id == Some(dependency) {
            self_entries += 1;
        } else {
            dependencies.push(dependency.to_owned());
        }
    }
    if let Some(dylib_id) = dylib_id {
        if self_entries != 1 {
            return Err(format!("otool -L must report exactly one matching LC_ID_DYLIB {dylib_id:?}, found {self_entries}"));
        }
    }
    Ok(dependencies)
}

fn name(line: &str) -> Result<&str, String> {
    let dependency = line
        .split_once(" (compatibility version ")
        .map_or(line, |(path, _)| path)
        .trim();
    if dependency.is_empty() {
        return Err("otool -L returned an empty dependency".into());
    }
    Ok(dependency)
}
