use super::*;
impl Contained {
    pub fn id(&self) -> u32 {
        self.pid
    }
    pub fn start(&mut self) -> Result<(), String> {
        if let Some(thread) = self.thread.as_ref() {
            let previous = unsafe { ResumeThread(thread.0) };
            if previous == u32::MAX {
                return Err(last("start contained process"));
            }
            if previous != 1 {
                return Err(format!(
                    "unexpected Windows start-gate suspension count: {previous}"
                ));
            }
        }
        self.thread.take();
        Ok(())
    }
    pub fn exited(&mut self) -> Result<bool, String> {
        match unsafe { WaitForSingleObject(self.process.0, 0) } {
            WAIT_OBJECT_0 => Ok(true),
            WAIT_TIMEOUT => Ok(false),
            _ => Err(last("wait contained process")),
        }
    }
}
