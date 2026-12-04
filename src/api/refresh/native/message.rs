use notify::{Event, EventKind};

#[derive(Debug)]
pub(crate) enum WatchMessage {
    Event(Event),
    Error(String),
}

impl WatchMessage {
    pub(super) fn wake() -> Self {
        Self::Event(Event::new(EventKind::Other))
    }
}
