use super::*;
use serde_json::{json, Value};
#[derive(Default, Debug)]
pub(super) struct Statistics {
    pub(super) expired: u64,
    pub(super) rejected: u64,
    cancelled: u64,
    completed: u64,
    wait: VecDeque<u64>,
    work: VecDeque<u64>,
}
mod record;
mod report;
