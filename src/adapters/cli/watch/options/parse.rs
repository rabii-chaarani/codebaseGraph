use super::*;
impl WatchOptions {
    pub(in crate::adapters::cli) fn parse(args: &[String]) -> Result<Self, String> {
        let mut options = Self {
            materialize: MaterializeOptions::default(),
            backend: WatchBackend::Auto,
            poll_ms: 500,
            debounce_ms: 250,
            max_iterations: None,
            once: false,
            help: false,
        };
        let mut forwarded = Vec::new();
        let mut index = 0;
        while index < args.len() {
            match args[index].as_str() {
                "-h" | "--help" => options.help = true,
                "--once" => options.once = true,
                _ if options.setting(args, index)? => index += 1,
                _ => forwarded.push(args[index].clone()),
            }
            index += 1;
        }
        options.materialize = MaterializeOptions::parse_with_command(&forwarded, "watch")?;
        Ok(options)
    }
}
