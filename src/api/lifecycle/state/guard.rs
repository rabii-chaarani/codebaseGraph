use super::*;
pub(in crate::api::lifecycle) fn reject_state_dir_root(repo_root: &Path) -> Result<(), String> {
    if repo_root
        .components()
        .any(|component| component.as_os_str() == ".codebaseGraph")
    {
        Err(format!(
            "Repository root may not be inside a .codebaseGraph state directory: {}",
            repo_root.display()
        ))
    } else {
        Ok(())
    }
}
