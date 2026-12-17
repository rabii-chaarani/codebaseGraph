use super::*;
pub(super) fn parse_command(command: &str, args: &[String]) -> Result<CliAction, String> {
    match command {
        "install" => local::parse_install(args),
        "mcp" => install::parse_mcp(args),
        "validate" => validate::parse_validate(args),
        "build" => build::parse_build(args),
        "serve" => options::parse_serve(args),
        "inspect" => inspect::parse_inspect(args),
        "check-links" => links::parse_check_links(args),
        command => Err(format!("unknown command: {command}\n\n{HELP_TEXT}")),
    }
}
