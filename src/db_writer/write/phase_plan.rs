use super::*;

pub(super) fn phase(
    request: &LadybugWriteRequest,
    step: Step<'_>,
    kind: IndexKind,
    runtime_loads: &[String],
) -> LadybugWritePhase {
    match step {
        Step::Node(i, s) => copy_phase(request, i, s, runtime_loads),
        Step::Connector(i, s) => copy_phase(request, i, s, &[]),
        Step::Index(table) if matches!(kind, IndexKind::Art) => LadybugWritePhase::ArtIndex {
            table: table.into(),
        },
        Step::Index(table) => LadybugWritePhase::Index {
            table: table.into(),
        },
    }
}

fn copy_phase(
    request: &LadybugWriteRequest,
    index: usize,
    statement: &str,
    runtime_loads: &[String],
) -> LadybugWritePhase {
    LadybugWritePhase::Copy {
        index,
        total: request.copy_statements.len(),
        statement: statement.to_string(),
        runtime_loads: runtime_loads.to_vec(),
    }
}
