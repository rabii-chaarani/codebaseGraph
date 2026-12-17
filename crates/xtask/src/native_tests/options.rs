use super::*;

pub(super) fn parse(args: &[String]) -> Result<(NativeTarget, Cohort, Option<Shard>), String> {
    let options = parse_options(args, &["--target", "--cohort", "--shard"])?;
    let target = NativeTarget::parse(required_option(&options, "--target")?)?;
    let selected = Cohort::parse(options.get("--cohort").map(String::as_str).unwrap_or("all"))?;
    let shard = options
        .get("--shard")
        .map(|s| Shard::parse(s))
        .transpose()?;
    if shard.is_some() && selected == Cohort::All {
        return Err("--shard requires the unit, generation or integration cohort".into());
    }
    ensure_native_host(target)?;
    Ok((target, selected, shard))
}
