use super::*;
impl MetadataOutputOptions {
    pub(crate) fn parse(args: &[String], command_name: &str) -> Result<Self, String> {
        let mut options = Self::block();
        let mut index = 0;
        while index < args.len() {
            let Some(step) = options.consume(args, index)? else {
                let other = &args[index];
                return Err(format!(
                    "unknown {command_name} option: {other}\n\n{}",
                    metadata_help(command_name)
                ));
            };
            index += step;
        }
        Ok(options)
    }
    pub(super) fn block() -> Self {
        Self {
            format: "block".to_string(),
            pretty: false,
            help: false,
        }
    }
}
