use super::*;
pub(super) fn parse_validate(args: &[String]) -> Result<CliAction, String> {
    let bundle = required_path(args.get(1), "validate <bundle>")?;
    let mut profile = ValidationProfile::Recommended;
    let mut json = false;
    let mut index = 2;
    while index < args.len() {
        match args[index].as_str() {
            "--profile" => {
                let value = required_value(args, index, "--profile")?;
                profile = options::profile(value)?;
                index += 2;
            }
            "--json" => {
                json = true;
                index += 1;
            }
            other => return Err(format!("unknown validate option: {other}\n\n{HELP_TEXT}")),
        }
    }
    Ok(CliAction::Request(CliRequest::Validate {
        bundle,
        profile,
        json,
    }))
}
