mod schema;

use super::{ConfigPaths, ProjectionFailure, Selectors};
use {
    crate::storage::inventory::real_path,
    crate::storage::maintenance::inspection::projection::ConfigField,
};

impl Selectors {
    pub(in crate::storage::maintenance::inspection::projection::binding::selectors::configured) fn apply_fields(
        &mut self,
        paths: &ConfigPaths<'_>,
    ) -> Result<(), ProjectionFailure> {
        self.managed = schema::managed(paths.projection)?;
        if self.managed {
            if let Some(storage) = paths.field(ConfigField::Storage)? {
                if !real_path(&storage) {
                    return Err(ProjectionFailure::Changed);
                }
                self.storage = storage;
            }
        }
        if let Some(database) = paths.field(ConfigField::Database)? {
            self.direct.database = database;
        }
        if let Some(manifest) = paths.field(ConfigField::Manifest)? {
            self.direct.manifest = manifest;
        }
        Ok(())
    }
}
