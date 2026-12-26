use super::*;
impl Drop for fixture::Reset {
    fn drop(&mut self) {
        PRODUCER_HOOK.with(|hook| {
            hook.borrow_mut().take();
        });
    }
}
