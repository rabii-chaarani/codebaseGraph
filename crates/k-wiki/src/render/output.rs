use super::*;
impl RenderSite {
    pub fn write_to(&self, output_root: impl AsRef<Path>) -> Result<(), RenderError> {
        let output_root = output_root.as_ref();
        fs::create_dir_all(output_root).map_err(RenderError::io)?;

        for page in &self.pages {
            write_file(output_root, &page.output_path, page.html.as_bytes())?;
        }
        for asset in &self.assets {
            write_file(output_root, &asset.output_path, &asset.bytes)?;
        }
        Ok(())
    }
}
pub(super) fn write_file(root: &Path, path: &Path, bytes: &[u8]) -> Result<(), RenderError> {
    let destination = contained_output_path(root, path)?;
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent).map_err(RenderError::io)?;
    }
    fs::write(destination, bytes).map_err(RenderError::io)
}
