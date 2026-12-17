mod options;
mod output;
use super::{acquire_and_classify, is_full_sha};
use std::path::Path;

pub(crate) fn run_ci_mode(args: Vec<String>) -> Result<(), String> {
    let options::Options {
        repo,
        base_sha,
        head_sha,
    } = options::parse(args)?;
    let repo = repo.ok_or_else(|| "ci-mode requires --repo <git-object-checkout>".to_string())?;
    let base_sha = base_sha.ok_or_else(|| "ci-mode requires --base-sha <full-sha>".to_string())?;
    let head_sha = head_sha.ok_or_else(|| "ci-mode requires --head-sha <full-sha>".to_string())?;
    if !is_full_sha(&base_sha) || !is_full_sha(&head_sha) {
        return Err("ci-mode requires full 40-character hexadecimal commit SHAs".to_string());
    }
    let decision = acquire_and_classify(Path::new(&repo), &base_sha, &head_sha);
    output::write_decision(decision, &base_sha, &head_sha)
}
