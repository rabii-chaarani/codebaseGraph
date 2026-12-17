use super::*;
impl Supervision {
    pub(super) fn run(
        &mut self,
        listener: &TcpListener,
        owner_gone: &AtomicBool,
        child: &mut platform::Contained,
        d: &BuildDescriptorV2,
        spec: &SpawnSpec,
    ) {
        while !self.stopped() {
            if owner_gone.load(Ordering::Acquire) {
                self.cancelled = true;
                break;
            }
            self.poll(listener, child, &d.nonce);
            if self.stopped() {
                break;
            }
            if self.exited(child) {
                break;
            }
            if self.started {
                self.sample(child.id(), spec);
            }
            thread::sleep(TICK);
        }
    }
    fn exited(&mut self, child: &mut platform::Contained) -> bool {
        match child.exited() {
            Ok(done) => done,
            Err(e) => {
                self.supervision_error = Some(e);
                true
            }
        }
    }
}
