pub(in crate::macos) fn parse_rpaths(text: &str) -> Result<Vec<String>, String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut rpaths = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        if lines[index].trim() != "cmd LC_RPATH" {
            index += 1;
            continue;
        }
        index += 1;
        let mut found = None;
        while index < lines.len() && !lines[index].trim_start().starts_with("cmd ") {
            if let Some(rest) = lines[index].trim().strip_prefix("path ") {
                found = Some(
                    rest.split_once(" (offset ")
                        .map_or(rest, |(path, _)| path)
                        .to_string(),
                );
                break;
            }
            index += 1;
        }
        let path = found.ok_or_else(|| "LC_RPATH has no path entry".to_string())?;
        rpaths.push(path);
    }
    Ok(rpaths)
}
