use super::*;
impl HealthOptions {
    pub(crate) fn parse(args: &[String]) -> Result<Self, String> {
        let mut options = Self::default();
        let mut index = 0;
        while index < args.len() {
            if paths::consume(&mut options.repo, args, index, "path")? {
                index += 2;
                continue;
            }
            match args[index].as_str() {
                "-h" | "--help" => options.help = true,
                "--confirm-legacy-quiescence" => options.confirm_legacy_quiescence = true,
                "--json" => options.json = true,
                other => {
                    return Err(format!(
                        "unknown check-health option: {other}\n\n{}",
                        graph_health_help()
                    ));
                }
            }
            index += 1;
        }
        Ok(options)
    }
}
