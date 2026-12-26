use super::{io, JsonFailure, ProjectionFailure, ResourceLimit};

impl From<ResourceLimit> for ProjectionFailure {
    fn from(value: ResourceLimit) -> Self {
        Self::Resource(value)
    }
}
impl From<JsonFailure> for ProjectionFailure {
    fn from(value: JsonFailure) -> Self {
        Self::Json(value)
    }
}
impl From<io::Error> for ProjectionFailure {
    fn from(value: io::Error) -> Self {
        Self::Io(value.kind())
    }
}
