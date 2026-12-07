use super::super::mailbox::Mailbox;
use super::super::{DriverError, DriverLiveness};

mod terminal;

// This finalizer owns no payload and performs only fixed control updates. In
// particular, dropping a caught panic payload may itself unwind past the outer
// catch; terminal publication must still happen without catching/retrying or
// leaking that payload. All bulk owners are declared/consumed after this guard.
pub(super) struct WorkerExit<'a> {
    pub(super) mailbox: &'a Mailbox,
}
pub(super) fn fail(mailbox: &Mailbox, error: DriverError) {
    let mut control = mailbox.lock();
    control.stopping = true;
    control.confirmation = false;
    control.confirmation_source = None;
    control.claimed_source = None;
    control.snapshot.running = false;
    control.snapshot.pending = true;
    // Failure and completed-attempt evidence are separate. A later prepare or
    // destructor panic cannot rewrite a prior attempt's binding/result.
    control.snapshot.liveness = DriverLiveness::Stopping;
    control.snapshot.failure = Some(error);
    mailbox.wake.notify_all();
}
