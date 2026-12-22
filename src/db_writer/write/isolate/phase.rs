use super::*;
pub(super) fn from_step(
    request: &LadybugWriteRequest,
    step: Step<'_>,
    runtime_loads: &[String],
) -> LadybugWritePhase {
    match step {
        Step::Node(i, s) => copy_phase(request, i, s, runtime_loads),
        Step::Connector(i, s) => copy_phase(request, i, s, &[]),
        Step::Index(table) => LadybugWritePhase::Index {
            table: table.into(),
        },
    }
}
