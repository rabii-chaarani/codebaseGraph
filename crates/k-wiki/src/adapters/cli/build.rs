use super::*;
pub(super) fn parse_build(args: &[String]) -> Result<CliAction, String> {
    let bundle = required_path(args.get(1), "build <bundle>")?;
    let mut out = None;
    let mut base_url = None;
    let mut index = 2;
    while index < args.len() {
        match args[index].as_str() {
            "--out" => {
                out = Some(PathBuf::from(required_value(args, index, "--out")?));
                index += 2;
            }
            "--base-url" => {
                base_url = Some(required_value(args, index, "--base-url")?.to_string());
                index += 2;
            }
            other => return Err(format!("unknown build option: {other}\n\n{HELP_TEXT}")),
        }
    }
    Ok(CliAction::Request(CliRequest::Build {
        bundle,
        out: out.ok_or_else(|| "--out is required".to_string())?,
        base_url,
    }))
}
