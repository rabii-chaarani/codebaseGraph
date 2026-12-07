use crate::storage::maintenance::lifecycle::generations::discovery::scan::walk::counts::Counts;

use super::name;

pub(super) struct Candidate<'a> {
    pub(super) id: &'a [u8],
    pub(super) generation: [u8; 128],
}

pub(super) fn select<'a>(
    name: &'a [u8],
    current: (&[u8; 128], u8),
    report: &mut Counts,
) -> Option<Candidate<'a>> {
    let Some(id) = name::valid(name) else {
        report.unknown();
        return None;
    };
    let mut generation = [0; 128];
    generation[..id.len()].copy_from_slice(id);
    if &generation == current.0 && id.len() == usize::from(current.1) {
        report.active = report.active.saturating_add(1);
        return None;
    }
    Some(Candidate { id, generation })
}
