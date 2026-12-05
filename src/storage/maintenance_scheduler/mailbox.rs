use std::sync::{Condvar, Mutex};

use super::control::Control;

mod access;

pub(super) struct Mailbox {
    control: Mutex<Control>,
    pub(super) wake: Condvar,
}
