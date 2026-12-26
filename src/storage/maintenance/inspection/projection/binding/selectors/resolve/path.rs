use super::{ConfigPaths, Path, PathBuf, PATH_BYTES};
use {
    crate::storage::maintenance::inspection::projection::ConfigField,
    crate::storage::maintenance::inspection::projection::ProjectionFailure,
};

impl ConfigPaths<'_> {
    pub(in crate::storage::maintenance::inspection::projection::binding::selectors) fn field(
        &self,
        field: ConfigField,
    ) -> Result<Option<PathBuf>, ProjectionFailure> {
        let Some(bytes) = self.projection.string(self.file, field, self.memory)? else {
            return Ok(None);
        };
        let text =
            std::str::from_utf8(bytes.as_slice()).map_err(|_| ProjectionFailure::InvalidString)?;
        if text.len() >= PATH_BYTES || text.as_bytes().contains(&0) {
            return Err(ProjectionFailure::InvalidString);
        }
        self.resolve(Path::new(text)).map(Some)
    }

    fn resolve(&self, value: &Path) -> Result<PathBuf, ProjectionFailure> {
        let result = if value.is_absolute() {
            value.to_owned()
        } else {
            self.config_file
                .parent()
                .ok_or(ProjectionFailure::InvalidString)?
                .join(value)
        };
        if result.as_os_str().as_encoded_bytes().len() >= PATH_BYTES {
            return Err(ProjectionFailure::InvalidString);
        }
        Ok(result)
    }
}
