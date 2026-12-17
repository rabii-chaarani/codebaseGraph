pub(crate) fn release_notes(changelog: &str, version: &str) -> Result<String, String> {
    let linked = format!("## [{version}](");
    let plain = format!("## {version}");
    let mut matches = 0;
    let mut collecting = false;
    let mut notes = Vec::new();
    for line in changelog.lines() {
        if line.starts_with("## ") {
            let selected = line.starts_with(&linked)
                || line == plain
                || line.starts_with(&format!("{plain} "));
            collecting = selected;
            matches += usize::from(selected);
        }
        if collecting {
            notes.push(line);
        }
    }
    if matches != 1 || notes.iter().skip(1).all(|line| line.trim().is_empty()) {
        return Err(format!(
            "expected one nonempty changelog section for {version}"
        ));
    }
    Ok(notes.join("\n").trim().to_string())
}
