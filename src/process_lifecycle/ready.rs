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
