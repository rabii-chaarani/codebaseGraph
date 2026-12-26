mod admission;
mod entry;
mod error;
mod receipt;
mod route;

use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::CandidateReport;
use std::fs::File;

struct Apply<'a> {
    work: &'a super::work::evidence::Retirement,
    root: &'a RootedDirectory,
    parent: &'a RootedDirectory,
    registry: &'a RootedDirectory,
    receipt: &'a mut File,
}
