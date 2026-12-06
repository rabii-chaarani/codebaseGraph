use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ResourceLimit,
    crate::storage::maintenance::inspection::projection::ConfigField,
    crate::storage::maintenance::inspection::projection::ConfigProjection,
    crate::storage::maintenance::inspection::projection::ProjectionFailure,
    crate::storage::maintenance::inspection::projection::ScalarProjection,
};

pub(super) fn paths(
    projection: &ConfigProjection,
    memory: &CleanupMemory,
) -> Result<MemoryReservation, ProjectionFailure> {
    let bytes = [
        ConfigField::Repository,
        ConfigField::Storage,
        ConfigField::Database,
        ConfigField::Manifest,
    ]
    .into_iter()
    .try_fold(0usize, |total, field| {
        let bytes = match projection.field(field) {
            ScalarProjection::String(span) => usize::try_from(span.decoded_bytes)
                .map_err(|_| ResourceLimit::ArithmeticOverflow)?,
            _ => 0,
        };
        bytes
            .checked_mul(48)
            .and_then(|bytes| total.checked_add(bytes))
            .ok_or(ResourceLimit::ArithmeticOverflow)
    })?;
    Ok(memory.reserve(bytes)?)
}
