use crate::storage::maintenance::inspection::validation::{
    JsonFailure, ResourceLimit, ValidationIssue,
};

impl From<ResourceLimit> for ValidationIssue {
    fn from(e: ResourceLimit) -> Self {
        Self::Resource(e)
    }
}
impl From<JsonFailure> for ValidationIssue {
    fn from(e: JsonFailure) -> Self {
        Self::Json(e)
    }
}
