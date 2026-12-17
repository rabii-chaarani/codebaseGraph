#[derive(Default)]
pub(super) struct Options {
    pub repo: Option<String>,
    pub base_sha: Option<String>,
    pub head_sha: Option<String>,
}

pub(super) fn parse(args: Vec<String>) -> Result<Options, String> {
    let mut options = Options::default();
    let mut args = args.into_iter();
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .ok_or_else(|| format!("ci-mode requires a value after {flag}"))?;
        let slot = match flag.as_str() {
            "--repo" => &mut options.repo,
            "--base-sha" => &mut options.base_sha,
            "--head-sha" => &mut options.head_sha,
            _ => return Err(format!("unknown ci-mode option: {flag}")),
        };
        if slot.replace(value).is_some() {
            return Err(format!("ci-mode option repeated: {flag}"));
        }
    }
    Ok(options)
}
