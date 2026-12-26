use super::*;
pub(in crate::adapters::cli::install::verify) fn set_directory(
    process: &mut Command,
    repo_root: Option<&Path>,
) {
    #[cfg(windows)]
    if let Some(root) = repo_root {
        if process.get_current_dir().is_none() {
            process.current_dir(root);
        }
    }
    #[cfg(not(windows))]
    let _ = (process, repo_root);
}
