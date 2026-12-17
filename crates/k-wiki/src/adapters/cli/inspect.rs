use super::*;
pub(super) fn parse_inspect(args: &[String]) -> Result<CliAction, String> {
    let bundle = required_path(args.get(1), "inspect <bundle>")?;
    let mut concept_id = None;
    let mut index = 2;
    while index < args.len() {
        match args[index].as_str() {
            "--concept" => {
                concept_id = Some(required_value(args, index, "--concept")?.to_string());
                index += 2;
            }
            other => return Err(format!("unknown inspect option: {other}\n\n{HELP_TEXT}")),
        }
    }
    Ok(CliAction::Request(CliRequest::Inspect {
        bundle,
        concept_id: concept_id.ok_or_else(|| "--concept is required".to_string())?,
    }))
}
