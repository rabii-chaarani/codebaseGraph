use std::path::Path;

use super::authority::Authority;
use super::budget::Budget;
use super::inspect::ObservedRoot;
use super::intent::Intent;
use super::site::Site;

mod build;
mod source;
mod stage;

pub(super) use stage::seal;

pub(super) struct Assembly<'a> {
    pub(super) root: &'a Path,
    pub(super) budget: Budget,
    pub(super) authority: Authority,
    pub(super) site: Site<'a>,
    pub(super) intent: Intent,
    pub(super) observed: ObservedRoot,
}
