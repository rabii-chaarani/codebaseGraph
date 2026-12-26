use super::*;
impl PreparedChild {
    pub fn descriptor(&self) -> &BuildDescriptorV2 {
        &self.descriptor
    }
    pub fn id(&self) -> u32 {
        self.descriptor.worker_pid
    }
    pub fn start(&mut self) -> Result<(), String> {
        control(&self.descriptor, "START")
    }
    pub fn take_stdout(&mut self) -> Option<ChildStdout> {
        self.guardian.stdout.take()
    }
}
impl Drop for PreparedChild {
    fn drop(&mut self) {
        self.owner.take();
    }
}
