use super::*;
/// Owned solely by the asynchronous caller. Dropping the future signals
/// its blocking task even when no MCP response can be sent.
#[derive(Default)]
pub(crate) struct Signal(pub(super) Arc<AtomicBool>);
impl Signal {
    pub(crate) fn token(&self) -> Arc<AtomicBool> {
        self.0.clone()
    }
}
