use super::*;
pub(in crate::adapters::install) fn configured_bundle_path(
    args: &[String],
) -> Result<PathBuf, String> {
    if args.len() != 2 || args.first().map(String::as_str) != Some("mcp") {
        return Err(
            "legacy k-wiki registration must use args [\"mcp\", \"<bundle-path>\"]".to_string(),
        );
    }
    let bundle = PathBuf::from(&args[1]).canonicalize().map_err(|error| {
        format!(
            "legacy k-wiki bundle {} could not be resolved: {error}",
            args[1]
        )
    })?;
    if !bundle.is_dir() || !bundle.join("index.md").is_file() {
        return Err(format!(
            "legacy k-wiki bundle {} is not a usable OKF bundle",
            bundle.display()
        ));
    }
    Ok(bundle)
}
