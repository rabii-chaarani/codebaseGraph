use super::*;
impl Contained {
    pub fn spawn(spec: &SpawnSpec, descriptor: &mut BuildDescriptorV2) -> Result<Self, String> {
        let name = job_name(descriptor)?;
        let job = job::create(&name)?;
        descriptor.proof = ContainmentProof::WindowsJob { name: name.clone() };
        // Recovery must know the job identity before any contained child exists.
        write_json(&descriptor.lifecycle_dir.join("proof.json"), descriptor)?;
        let pi = startup::spawn(spec, &job, &name)?;
        let contained = Self {
            job,
            process: Handle(pi.hProcess),
            thread: Some(Handle(pi.hThread)),
            pid: pi.dwProcessId,
            teardown_attempted: false,
        };
        let mut member = 0;
        if unsafe { IsProcessInJob(contained.process.0, contained.job.0, &mut member) } == 0 {
            return Err(last("verify contained process membership"));
        }
        windows_membership::membership(member)?;
        Ok(contained)
    }
}
