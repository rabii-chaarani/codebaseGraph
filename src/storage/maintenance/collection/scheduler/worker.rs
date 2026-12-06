use super::TargetBinding;

mod attempt;
mod execute;
mod exit;
mod mutation;
mod run;
mod start;

pub(crate) use mutation::LegacyQuiescenceConfirmation;
pub(super) use start::start_driver;
#[cfg(test)]
pub(super) use start::INJECT_SPAWN_FAILURE;

pub(super) const THREAD_STACK: usize = 256 * 1024;

/// Binding and mailbox sequence selected for one worker pass.
struct Attempt {
    binding: TargetBinding,
    generation: u64,
    triggers: u8,
    sequence: u64,
}
