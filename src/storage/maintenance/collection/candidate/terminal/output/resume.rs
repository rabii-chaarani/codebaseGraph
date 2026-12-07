mod apply;
mod prefix;
mod replay;

use super::wire::WORKSPACE_RETIRE_BYTES;
use super::work::evidence::Retirement;

pub(super) struct Recovery<'a> {
    pub(super) retirement: &'a mut Retirement,
    pub(super) held_payload: bool,
    pub(super) source_epoch: u64,
    pub(super) admission_epoch: u64,
}
