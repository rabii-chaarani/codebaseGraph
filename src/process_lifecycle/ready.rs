use super::*;
impl PreparedChild {
    pub(super) fn ready(
        mut guardian: GuardianChild,
        spec: &SpawnSpec,
        dir: &Path,
    ) -> Result<Self, String> {
        let owner = guardian.stdin.take();
        let descriptor = await_ready(&mut guardian, spec, dir)?;
        Ok(Self {
            guardian,
            owner,
            descriptor,
            outcome: None,
        })
    }
}
fn await_ready(
    guardian: &mut GuardianChild,
    spec: &SpawnSpec,
    dir: &Path,
) -> Result<BuildDescriptorV2, String> {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        if let Ok(bytes) = fs::read(dir.join("ready.json")) {
            return serde_json::from_slice(&bytes).map_err(err);
        }
        if let Some(status) = guardian.try_wait().map_err(err)? {
            return Err(format!(
                "build guardian failed before READY: {status}; inspect {}",
                spec.stderr_path.display()
            ));
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "build guardian READY timed out; retain {}",
                dir.display()
            ));
        }
        thread::sleep(TICK);
    }
}

/// Recovery may reuse only the registration bound into the original launch.
/// The caller must prove empty containment independently before disposal.
pub(crate) fn recorded_startup(
    descriptor: &BuildDescriptorV2,
    expected: &SpawnSpec,
) -> Option<crate::storage::maintenance::lifecycle::controls::WorkspaceStartupBinding> {
    let dir = &descriptor.lifecycle_dir;
    if descriptor.build_id.len() != 64
        || !descriptor.build_id.bytes().all(|b| b.is_ascii_hexdigit())
        || *dir
            != expected
                .workspace
                .join(format!(".lifecycle-{}", descriptor.build_id))
        || !dir.symlink_metadata().ok()?.is_dir()
    {
        return None;
    }
    let ready: BuildDescriptorV2 = serde_json::from_slice(&read_record(dir, "ready.json")?).ok()?;
    let launch: Launch = serde_json::from_slice(&read_record(dir, "launch.json")?).ok()?;
    if serde_json::to_vec(&ready).ok()? != serde_json::to_vec(descriptor).ok()?
        || launch.descriptor.version != descriptor.version
        || launch.descriptor.nonce != descriptor.nonce
        || launch.descriptor.build_id != descriptor.build_id
        || launch.descriptor.lifecycle_dir != *dir
        || launch.spec.workspace != expected.workspace
        || launch.spec.args != expected.args
        || launch.spec.stderr_path != expected.stderr_path
    {
        return None;
    }
    launch.workspace_startup
}

fn read_record(dir: &Path, name: &str) -> Option<Vec<u8>> {
    let path = dir.join(name);
    let metadata = path.symlink_metadata().ok()?;
    if !metadata.is_file() || metadata.len() > 1024 * 1024 {
        return None;
    }
    fs::read(path).ok()
}
