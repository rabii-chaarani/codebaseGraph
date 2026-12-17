use super::*;

pub(super) fn visit(
    request: &LadybugWriteRequest,
    mut emit: impl FnMut(Step<'_>) -> Result<(), NativeError>,
) -> Result<(), NativeError> {
    let split = connectors::connector_start(request);
    let mut indexes = Indexes {
        early: tables_requiring_early_index(&request.copy_statements[..split])?,
        ..Default::default()
    };
    nodes::visit(request, split, &mut indexes, &mut emit)?;
    for table in &indexes.pending {
        emit(Step::Index(table))?;
    }
    for (index, statement) in request.copy_statements.iter().enumerate().skip(split) {
        emit(Step::Connector(index, statement))?;
    }
    Ok(())
}
