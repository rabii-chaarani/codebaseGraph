use crate::storage::locks::FixedLockedFile;

use super::super::parent_controls::ParentControls;
use super::super::transport::Transport;

mod completion;
mod retire;
mod run;

pub(super) struct Effects<'a> {
    pub(super) usable: &'a mut bool,
    pub(super) transport: &'a mut Transport,
    pub(super) controls: &'a ParentControls,
    pub(super) guards: &'a mut [Option<FixedLockedFile>; 3],
    pub(super) effect_entries: usize,
    pub(super) done_entries: usize,
}
