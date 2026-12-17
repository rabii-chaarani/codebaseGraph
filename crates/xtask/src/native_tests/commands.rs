mod packages;
use super::{Cohort, NativeTarget};
use crate::native_capture::native_test_command;
use serde_json::Value;
fn windows_preflight(base: &[String]) -> Vec<String> {
    let mut regressions = base.to_vec();
    regressions.extend(
        [
            "--lib",
            "--",
            "storage::locks::",
            "maintenance_legacy_bootstrap::",
            "dc_workspace_root_removal_restarts",
            "managed_read_recovery_does_not_recreate",
            "dc_generation_actual_",
            "dc_generation_engine_actual_",
            "maintenance_projection::tests::",
            "busy_writer_is_reported",
            "dc_s2_current_v2_receipt",
            "dc_s5_canonical_only_real_producer_spare_key",
            "dc_s5_artifact_use_lease_defers_obsolete_key_until_release",
            "dc_s5_real_copied_orphan_staging_requires_confirmation_then_retires_without_source_edit",
            "dc_s5_real_reader_lease_protects_predecessor_until_release",
        ]
        .map(str::to_owned),
    );
    regressions
}

pub(super) fn commands(
    target: NativeTarget,
    selected: Cohort,
    inventory: &[Value],
) -> Vec<Vec<String>> {
    let base: Vec<String> = native_test_command(target)
        .into_iter()
        .map(str::to_owned)
        .collect();

    let mut commands = Vec::new();
    if matches!(selected, Cohort::All | Cohort::Unit) && target == NativeTarget::WindowsX86_64 {
        commands.push(windows_preflight(&base));
    }
    match selected {
        Cohort::All => {
            let mut command = base;
            command.push("--no-fail-fast".into());
            commands.push(command);
        }
        Cohort::Unit => {
            let mut command = base;
            command.extend(["--lib", "--bins", "--examples"].map(str::to_owned));
            commands.push(command);
        }
        _ => commands.extend(packages::selected(target, selected, inventory, base)),
    }
    commands
}
