use super::super::super::super::maintenance_controls::WorkspaceCreatedControl;
use super::super::WorkspaceOriginFacts;
use super::receipt::write_bound;
use crate::error::NativeError;

/// Bind the actual temporary name and the producer's intended publication name.
pub(crate) fn record_created_workspace_control(
    output: &WorkspaceCreatedControl,
) -> Result<(), NativeError> {
    let intended = output.intended_name();
    if intended.is_empty() || intended.len() > 255 {
        return Err(NativeError::InvalidInput(
            "workspace_control_name_invalid".into(),
        ));
    }
    let mut receipt = output.create_origin()?;
    let mut bound = WorkspaceOriginFacts::bound(output.origin_binding(), receipt.identity());
    bound.control = true;
    bound.intended_name_len = intended.len() as u8;
    bound.intended_name[..intended.len()].copy_from_slice(intended);
    write_bound(
        &mut receipt,
        bound,
        "workspace_control_origin_readback_changed",
    )
}
