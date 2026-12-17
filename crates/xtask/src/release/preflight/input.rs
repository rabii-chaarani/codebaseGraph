use super::super::destination::report_path_outside_source;
use std::path::{Path, PathBuf};
pub(super) struct Input {
    pub source_dir: PathBuf,
    pub source_sha: String,
    pub tag: String,
    pub version: String,
    pub output_path: PathBuf,
}
pub(super) fn parse(args: &[String]) -> Result<Input, String> {
    let options =
        crate::parse_options(args, &["--source-dir", "--source-sha", "--tag", "--output"])?;
    let source_dir = Path::new(crate::required_option(&options, "--source-dir")?);
    let source_sha = crate::required_option(&options, "--source-sha")?;
    crate::validate_commit_sha(source_sha)?;
    let tag = crate::required_option(&options, "--tag")?;
    let version = crate::ci::validate_release_tag(tag)?;
    let output_argument = Path::new(crate::required_option(&options, "--output")?);
    let output_path = report_path_outside_source(source_dir, output_argument)?;

    Ok(Input {
        source_dir: source_dir.into(),
        source_sha: source_sha.into(),
        tag: tag.into(),
        version,
        output_path,
    })
}
