use std::time::Instant;

use super::super::super::control::Control;
use super::super::super::mailbox::Mailbox;
use super::super::Attempt;

pub(super) fn next(mailbox: &Mailbox, origin: &Instant) -> Option<Attempt> {
    let mut control = mailbox.lock();
    loop {
        if control.stopping {
            control.snapshot.running = false;
            return None;
        }
        if control.capturing_source {
            control = mailbox
                .wake
                .wait(control)
                .unwrap_or_else(|error| error.into_inner());
            continue;
        }
        let now = origin.elapsed();
        if let Some((triggers, sequence)) = control.scheduler.begin(now) {
            return Some(selected(&mut control, triggers, sequence));
        }
        let wait = control.scheduler.next_due.saturating_sub(now);
        control = mailbox
            .wake
            .wait_timeout(control, wait)
            .unwrap_or_else(|error| error.into_inner())
            .0;
    }
}

fn selected(control: &mut Control, triggers: u8, sequence: u64) -> Attempt {
    control.snapshot.running = true;
    Attempt {
        binding: control.binding,
        generation: control.generation,
        triggers,
        sequence,
    }
}
