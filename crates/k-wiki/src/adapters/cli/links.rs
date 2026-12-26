use super::*;
pub(super) fn parse_check_links(args: &[String]) -> Result<CliAction, String> {
    let bundle = required_path(args.get(1), "check-links <bundle>")?;
    let mut include_external = false;
    let mut index = 2;
    while index < args.len() {
        match args[index].as_str() {
            "--include-external" => {
                include_external = true;
                index += 1;
            }
            other => {
                return Err(format!(
                    "unknown check-links option: {other}\n\n{HELP_TEXT}"
                ))
            }
        }
    }
    Ok(CliAction::Request(CliRequest::CheckLinks {
        bundle,
        include_external,
    }))
}
