use super::*;
#[derive(Default)]
pub(crate) struct Signal(Arc<AtomicBool>);
impl Signal {
    pub(crate) fn token(&self) -> Arc<AtomicBool> {
        self.0.clone()
    }
}
impl Drop for Signal {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
    }
}
