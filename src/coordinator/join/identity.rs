use super::*;
impl JoinState {
    pub(super) fn targets_current_thread(&self) -> bool {
        let target = match self {
            Self::Joining(id) => *id,
            Self::Running(handle) => handle.thread().id(),
            _ => return false,
        };
        target == thread::current().id()
    }
}
