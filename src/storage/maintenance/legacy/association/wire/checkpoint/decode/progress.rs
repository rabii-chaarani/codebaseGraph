use super::{LegacyIssue, LEGACY_CHECKPOINT_BYTES};
use crate::storage::maintenance::legacy::association::{wire::integer::get_u64, Span, Stage};

mod bounds;
mod previous;

pub(super) struct Progress {
    pub(super) files: Span,
    pub(super) next: u64,
    pub(super) previous: Option<Span>,
    pub(super) count: u64,
    pub(super) stage: Stage,
}

pub(super) fn read(
    bytes: &[u8; LEGACY_CHECKPOINT_BYTES],
    manifest_len: u64,
) -> Result<Progress, LegacyIssue> {
    let files = Span {
        start: get_u64(&bytes[736..]),
        end: get_u64(&bytes[744..]),
    };
    let next = get_u64(&bytes[752..]);
    let previous = previous::read(bytes)?;
    let count = get_u64(&bytes[776..]);
    let stage = match bytes[8] {
        0 => Stage::Catalog,
        1 => Stage::Caches,
        2 => Stage::Join,
        _ => Stage::Done,
    };
    let progress = Progress {
        files,
        next,
        previous,
        count,
        stage,
    };
    bounds::verify(&progress, manifest_len)?;
    previous::verify(progress.previous, manifest_len)?;
    Ok(progress)
}
