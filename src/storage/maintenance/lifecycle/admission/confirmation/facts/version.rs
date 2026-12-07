use super::super::super::{invalid, AdmissionError, MaintenanceTarget, Problem, RootedDirectory};
use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::legacy::guard::LegacyPhase;

/// Fixed request-time source facts, separate from runtime target identity.
/// Equality binds the exact default pair, both recognized cache incarnations,
/// and the complete native DB/manifest stamps. It is no mutation authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LegacyConfirmationVersion {
    pub(in crate::storage::maintenance::lifecycle::admission::confirmation) state: FileIdentity,
    pub(in crate::storage::maintenance::lifecycle::admission::confirmation) gate: FileIdentity,
    pub(in crate::storage::maintenance::lifecycle::admission::confirmation) nonce: [u8; 32],
    pub(in crate::storage::maintenance::lifecycle::admission::confirmation) version: u64,
    pub(in crate::storage::maintenance::lifecycle::admission::confirmation) job: [u8; 32],
    pub(in crate::storage::maintenance::lifecycle::admission::confirmation) phase: LegacyPhase,
}
pub(in crate::storage) fn legacy_confirmation_version_from_records(
    binding: &crate::storage::maintenance::legacy::guard::Binding,
    record: &crate::storage::maintenance::legacy::guard::Record,
) -> LegacyConfirmationVersion {
    LegacyConfirmationVersion {
        state: binding.state,
        gate: binding.gate,
        nonce: binding.nonce,
        version: record.version,
        job: record.job,
        phase: record.phase,
    }
}
pub(in crate::storage::maintenance::lifecycle::admission::confirmation) fn legacy_confirmation_version(
    target: &MaintenanceTarget,
) -> Result<Option<LegacyConfirmationVersion>, AdmissionError> {
    use crate::storage::maintenance::legacy::guard as legacy;
    let root = RootedDirectory::open_readonly_root(
        &target.state_root,
        crate::storage::locks::path_identity(&target.state_root)
            .map_err(|_| invalid(Problem::Changed))?,
    )?;
    let state = match root.open_readonly_file(legacy::STATE) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let gate = root.open_readonly_file(legacy::GATE)?;
    let observed = legacy::observe_files(&root, &gate, &state)?;
    Ok(Some(legacy_confirmation_version_from_records(
        &observed.binding,
        &observed.record,
    )))
}
