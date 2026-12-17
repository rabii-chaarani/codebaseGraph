pub(super) fn check(output: std::process::Output) -> Result<(), String> {
    if !output.status.success() {
        return Err(format!(
            "wiki MCP smoke failed with status {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let stdout = String::from_utf8(output.stdout).map_err(|error| error.to_string())?;
    let names = [
        "Knowledge Wiki",
        "wiki_get_concept",
        "wiki_populate_page",
        "wiki_validate",
        "wiki_check_links",
        "wiki_build",
    ];
    if !names
        .iter()
        .all(|name| stdout.contains(&format!(r#""name":"{name}""#)))
    {
        return Err("wiki MCP smoke did not advertise the Knowledge Wiki schema".to_string());
    }
    Ok(())
}
