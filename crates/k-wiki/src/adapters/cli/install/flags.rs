use super::*;
#[derive(Default)]
pub(super) struct Flags<'a> {
    pub(super) values: std::collections::BTreeMap<&'a str, String>,
    pub(super) dry_run: bool,
    pub(super) verify: bool,
}
pub(super) fn parse(args: &[String]) -> Result<Flags<'_>, String> {
    let mut flags = Flags::default();
    let mut args = args.iter().map(String::as_str);
    while let Some(flag) = args.next() {
        match flag {
            "--verify" => flags.verify = true,
            "--dry-run" => flags.dry_run = true,
            "--client" | "--scope" | "--name" | "--client-config-path" | "--repo-root" => {
                let value = args
                    .next()
                    .ok_or_else(|| format!("{flag} requires a value"))?;
                flags.values.insert(flag, value.to_owned());
            }
            other => {
                return Err(format!(
                    "unknown mcp install option: {other}\n\n{HELP_TEXT}"
                ))
            }
        }
    }
    Ok(flags)
}
