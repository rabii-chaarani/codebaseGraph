use super::{DirectPublishPhase, NativeError};
use std::{cell::RefCell, path::PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Point {
    AfterShadowRename(PathBuf),
    AfterCandidateRename(PathBuf),
    BeforeCheckpoint(DirectPublishPhase),
}

thread_local! {
    static ARMED: RefCell<Option<Point>> = const { RefCell::new(None) };
}

pub(crate) struct Guard;

pub(crate) fn arm(point: Point) -> Guard {
    ARMED.with(|armed| {
        assert!(armed.borrow().is_none(), "a Direct fault is already armed");
        *armed.borrow_mut() = Some(point);
    });
    Guard
}

impl Drop for Guard {
    fn drop(&mut self) {
        ARMED.with(|armed| *armed.borrow_mut() = None);
    }
}

pub(super) fn check(point: &Point) -> Result<(), NativeError> {
    ARMED.with(|armed| {
        if armed.borrow().as_ref() == Some(point) {
            *armed.borrow_mut() = None;
            Err(NativeError::Io(std::io::Error::other(format!(
                "injected Direct publication interruption: {point:?}"
            ))))
        } else {
            Ok(())
        }
    })
}
