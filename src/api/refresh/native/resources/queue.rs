use crate::api::refresh::native::message::WatchMessage;
use std::{
    collections::VecDeque,
    sync::{atomic::AtomicBool, mpsc::Receiver, Arc},
};

pub(in crate::api::refresh::native) struct WatchQueue {
    pub(in crate::api::refresh::native) rx: Receiver<WatchMessage>,
    pub(in crate::api::refresh::native) overflowed: Arc<AtomicBool>,
    pub(in crate::api::refresh::native) queued: VecDeque<WatchMessage>,
}

pub(in crate::api::refresh) struct WatchInput<'a> {
    pub(in crate::api::refresh) rx: &'a Receiver<WatchMessage>,
    pub(in crate::api::refresh) overflowed: Option<&'a AtomicBool>,
    pub(in crate::api::refresh) queued: &'a mut VecDeque<WatchMessage>,
}
