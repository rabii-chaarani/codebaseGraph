mod prefix;

use super::super::super::super::{io, RootedDirectory};
use super::{CandidateError, CandidateReport, WorkCategory};
use crate::storage::maintenance::cursor::FairSelection;

struct Visit<'a> {
    select: &'a mut FairSelection,
    category: Option<WorkCategory>,
    cancel: &'a dyn Fn() -> bool,
    report: &'a mut CandidateReport,
}

pub(in crate::storage::maintenance::collection::candidate::artifact::select::find) fn entries(
    root: &RootedDirectory,
    select: &mut FairSelection,
    category: Option<WorkCategory>,
    cancel: &dyn Fn() -> bool,
    report: &mut CandidateReport,
) -> Result<(), CandidateError> {
    let mut scratch = [0; 4096];
    let mut child_scratch = [0; 4096];
    let mut visit = Visit {
        select,
        category,
        cancel,
        report,
    };
    root.visit_entries(&mut scratch, &mut |name| {
        visit.prefix(root, name, &mut child_scratch)
    })
    .map_err(|error| {
        if cancel() {
            CandidateError::Cancelled
        } else {
            io(error)
        }
    })
}
