use super::*;
pub(super) fn parse_install(args: &[String]) -> Result<CliAction, String> {
    let mut repo_root = None;
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--repo-root" => {
                repo_root = Some(PathBuf::from(required_value(args, index, "--repo-root")?));
                index += 2;
            }
            other => return Err(format!("unknown install option: {other}\n\n{HELP_TEXT}")),
        }
    }
    Ok(CliAction::Request(CliRequest::Install { repo_root }))
}
