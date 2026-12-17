use super::*;
pub(super) fn visit(
    request: &LadybugWriteRequest,
    split: usize,
    indexes: &mut Indexes,
    mut emit: impl FnMut(Step<'_>) -> Result<(), NativeError>,
) -> Result<(), NativeError> {
    for (index, statement) in request.copy_statements[..split].iter().enumerate() {
        emit(Step::Node(index, statement))?;
        if request.defer_hash_indexes {
            if let Some(table) = indexes.record(statement)? {
                emit(Step::Index(table))?;
            }
        }
    }
    Ok(())
}
