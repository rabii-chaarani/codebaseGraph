use std::cell::RefCell;
thread_local! {
    pub(super) static BUILD: RefCell<Option<String>> = const { RefCell::new(None) };
}

pub(in crate::materialization_worker) fn with_build<T>(id: &str, work: impl FnOnce() -> T) -> T {
    let _restore = Restore(BUILD.replace(Some(id.to_owned())));
    work()
}

struct Restore(Option<String>);
impl Drop for Restore {
    fn drop(&mut self) {
        BUILD.set(self.0.take());
    }
}
