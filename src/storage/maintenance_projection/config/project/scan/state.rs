mod depth;
mod fields;

use super::ScalarProjection;
use crate::storage::maintenance_projection::ConfigField;

pub(super) struct ProjectionScan {
    fields: [ScalarProjection; 5],
    depth: usize,
    key: Option<ConfigField>,
    root: bool,
}
