use super::*;

pub(super) fn consume(
    repo: &mut RepoSelector,
    args: &[String],
    index: usize,
    expected: &str,
) -> Result<bool, String> {
    let (field, name) = match args[index].as_str() {
        "--repo-root" | "--source-root" => (&mut repo.repo_root, "--repo-root"),
        "--config" => (&mut repo.config_path, "--config"),
        "--db" => (&mut repo.db_path, "--db"),
        "--manifest" => (&mut repo.manifest_path, "--manifest"),
        _ => return Ok(false),
    };
    let value = args
        .get(index + 1)
        .ok_or_else(|| format!("{name} requires a {expected}"))?;
    *field = Some(value.into());
    Ok(true)
}
