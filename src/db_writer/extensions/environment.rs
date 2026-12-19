use super::*;
pub(super) fn ladybug_home_dir() -> Result<PathBuf, NativeError> {
    let variable = platform::HOME_VARIABLE;
    std::env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| !path.as_os_str().is_empty())
        .ok_or_else(|| {
            NativeError::Database(format!(
                "LadyBug extension cache cannot be seeded because {variable} is not set"
            ))
        })
}
