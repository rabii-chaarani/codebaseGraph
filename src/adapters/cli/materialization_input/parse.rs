use super::*;
impl MaterializeOptions {
    pub(crate) fn parse(args: &[String]) -> Result<Self, String> {
        Self::parse_with_command(args, "build")
    }

    pub(crate) fn parse_with_command(args: &[String], command_name: &str) -> Result<Self, String> {
        let mut options = Self {
            input: crate::api::MaterializeOptions {
                include_fts: false,
                use_git: true,
                ..Default::default()
            },
            ..Self::default()
        };
        let mut index = 0;
        while index < args.len() {
            if options.flag(&args[index]) {
                index += 1;
                continue;
            }
            if !options.apply_path(args, index)?
                && !options.apply_selection(args, index)?
                && !options.apply_limit(args, index)?
            {
                let other = &args[index];
                return Err(format!(
                    "unknown {command_name} option: {other}\n\n{}",
                    materialize_like_help(command_name)
                ));
            }
            index += 2;
        }
        Ok(options)
    }
}
