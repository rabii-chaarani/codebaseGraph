use super::*;
pub(super) fn paths(spec: &mut SpawnSpec) -> Result<(), String> {
    // Recovery evidence must survive later process cwd changes. Program and
    // argument interpretation still uses the caller's inherited cwd/PATH.
    if spec.workspace.is_relative() || spec.stderr_path.is_relative() {
        let cwd = std::env::current_dir().map_err(err)?;
        if spec.workspace.is_relative() {
            spec.workspace = cwd.join(&spec.workspace);
        }
        if spec.stderr_path.is_relative() {
            spec.stderr_path = cwd.join(&spec.stderr_path);
        }
    }
    Ok(())
}
