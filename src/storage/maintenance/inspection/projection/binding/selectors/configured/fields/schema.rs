use super::{ConfigField, ProjectionFailure};
use {
    crate::storage::maintenance::inspection::projection::ConfigProjection,
    crate::storage::maintenance::inspection::projection::ScalarProjection,
};

pub(super) fn managed(projection: &ConfigProjection) -> Result<bool, ProjectionFailure> {
    match projection.field(ConfigField::SchemaVersion) {
        ScalarProjection::Missing
        | ScalarProjection::Null
        | ScalarProjection::Number { unsigned: Some(1) } => Ok(false),
        ScalarProjection::Number {
            unsigned: Some(2 | 3),
        } => Ok(true),
        _ => Err(ProjectionFailure::InvalidNumber),
    }
}
