use super::*;
pub(super) fn resolve(args: &[String], bundle_root: &Path) -> Result<PathBuf, Value> {
    let expected_bundle = bundle_root.canonicalize().map_err(|error| {
        verification_error(&format!("configured bundle could not be resolved: {error}"))
    })?;
    if args.len() != 2
        || args.first().map(String::as_str) != Some("mcp")
        || Path::new(&args[1]).canonicalize().ok().as_ref() != Some(&expected_bundle)
    {
        return Err(verification_error(
            "installed descriptor does not target the expected bundle",
        ));
    }
    Ok(expected_bundle)
}
