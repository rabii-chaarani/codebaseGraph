use super::super::StagingProfile;
use super::StagingIssue;

pub(super) fn check(
    previous: Option<StagingProfile>,
    next: StagingProfile,
) -> Result<(), StagingIssue> {
    let expected = match previous {
        Some(previous) if same(previous, next) => previous.chunk.checked_add(1),
        _ => Some(0),
    };
    if expected != Some(next.chunk) {
        return Err(StagingIssue::Unknown);
    }
    Ok(())
}

pub(in crate::storage::maintenance::legacy::staging::replay::chunk) fn same(
    previous: StagingProfile,
    next: StagingProfile,
) -> bool {
    previous.kind == next.kind
        && previous.table == next.table
        && previous.from == next.from
        && previous.to == next.to
}
