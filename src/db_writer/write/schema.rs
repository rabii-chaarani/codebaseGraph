use super::*;

pub(super) fn setup(statements: Vec<&str>) -> (Vec<String>, Vec<String>) {
    let pre_copy = statements
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    let runtime_loads = pre_copy
        .iter()
        .filter(|statement| {
            statement
                .trim_start()
                .get(.."LOAD ".len())
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case("LOAD "))
        })
        .cloned()
        .collect::<Vec<_>>();
    (pre_copy, runtime_loads)
}
pub(super) fn complete(
    request: &LadybugWriteRequest,
    statements: Vec<&str>,
    runtime_loads: Vec<String>,
    mut execute: impl FnMut(&LadybugWriteRequest, LadybugWritePhase) -> Result<u64, NativeError>,
    mut high_water_bytes: u64,
) -> Result<LadybugWriteMetrics, NativeError> {
    for statement in statements {
        high_water_bytes = high_water_bytes.max(execute(
            request,
            LadybugWritePhase::PostCopy {
                statement: statement.to_string(),
                runtime_loads: runtime_loads.clone(),
            },
        )?);
    }
    Ok(LadybugWriteMetrics { high_water_bytes })
}

pub(super) fn initialize(
    request: &LadybugWriteRequest,
    pre_copy: Vec<String>,
    execute: &mut impl FnMut(&LadybugWriteRequest, LadybugWritePhase) -> Result<u64, NativeError>,
) -> Result<u64, NativeError> {
    // Parsing, external sorting, and sidecar construction can leave free pages
    // resident in the parent allocator. Return them before the first Ladybug
    // child so the combined parent+child RSS supervisor measures live work.
    release_unused_allocator_pages();
    execute(
        request,
        LadybugWritePhase::Schema {
            defer_hash_indexes: request.defer_hash_indexes,
            statements: pre_copy,
        },
    )
}
