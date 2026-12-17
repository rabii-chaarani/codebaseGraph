use super::HttpServeOptions;
impl HttpServeOptions {
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let mut options = Self::default();
        let mut index = 0;
        while index < args.len() {
            match args[index].as_str() {
                "--host" => {
                    options.host = required_value(args, index, "--host")?.to_string();
                    index += 2;
                }
                "--port" => {
                    options.port = required_value(args, index, "--port")?
                        .parse()
                        .map_err(|_| "--port must be between 0 and 65535".to_string())?;
                    index += 2;
                }
                other => return Err(format!("unknown serve option: {other}")),
            }
        }
        options.validate()?;
        Ok(options)
    }
}
fn required_value<'a>(args: &'a [String], index: usize, flag: &str) -> Result<&'a str, String> {
    args.get(index + 1)
        .map(String::as_str)
        .ok_or_else(|| format!("{flag} requires a value"))
}
