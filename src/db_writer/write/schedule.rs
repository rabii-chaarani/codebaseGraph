use super::*;

#[cfg(test)]
pub(super) fn visit(
    request: &LadybugWriteRequest,
    mut emit: impl FnMut(Step<'_>) -> Result<(), NativeError>,
) -> Result<(), NativeError> {
    visit_with(request, IndexKind::Hash, |step, _| emit(step))
}

pub(super) fn visit_with(
    request: &LadybugWriteRequest,
    single: IndexKind,
    mut emit: impl FnMut(Step<'_>, IndexKind) -> Result<(), NativeError>,
) -> Result<(), NativeError> {
    let split = connectors::connector_start(request);
    let mut indexes = Indexes {
        early: tables_requiring_early_index(&request.copy_statements[..split])?,
        ..Default::default()
    };
    nodes::visit(request, split, &mut indexes, |step| {
        emit(step, IndexKind::Hash)
    })?;
    for table in &indexes.pending {
        emit(Step::Index(table), single)?;
    }
    for (index, statement) in request.copy_statements.iter().enumerate().skip(split) {
        emit(Step::Connector(index, statement), IndexKind::Hash)?;
    }
    Ok(())
}
