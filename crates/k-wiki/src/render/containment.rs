use super::*;
pub(super) fn contained_output_path(
    output_root: &Path,
    relative_path: &Path,
) -> Result<PathBuf, RenderError> {
    if relative_path.is_absolute() {
        return Err(RenderError::new(format!(
            "output path escapes render root: {}",
            relative_path.display()
        )));
    }

    let mut contained = PathBuf::from(output_root);
    for component in relative_path.components() {
        match component {
            Component::CurDir => {}
            Component::Normal(segment) => contained.push(segment),
            Component::ParentDir | Component::Prefix(_) | Component::RootDir => {
                return Err(RenderError::new(format!(
                    "output path escapes render root: {}",
                    relative_path.display()
                )))
            }
        }
    }
    Ok(contained)
}
