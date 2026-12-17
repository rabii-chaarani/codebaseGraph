use super::*;
pub(super) fn parse_serve(args: &[String]) -> Result<CliAction, String> {
    let bundle = required_path(args.get(1), "serve <bundle>")?;
    let options = HttpServeOptions::parse(&args[2..])?;
    Ok(CliAction::Request(CliRequest::Serve { bundle, options }))
}

pub(super) fn required_path(value: Option<&String>, usage: &str) -> Result<PathBuf, String> {
    value
        .map(PathBuf::from)
        .ok_or_else(|| format!("missing required argument: {usage}"))
}

pub(super) fn required_value<'a>(
    args: &'a [String],
    index: usize,
    flag: &str,
) -> Result<&'a str, String> {
    args.get(index + 1)
        .map(String::as_str)
        .ok_or_else(|| format!("{flag} requires a value"))
}
pub(super) fn profile(value: &str) -> Result<ValidationProfile, String> {
    Ok(match value {
        "consume" => ValidationProfile::Consume,
        "conformant" => ValidationProfile::Conformant,
        "recommended" => ValidationProfile::Recommended,
        _ => {
            return Err("--profile must be one of consume, conformant, or recommended".to_string())
        }
    })
}
