mod budget;
pub(super) use budget::reserve;

use super::super::input::LINE_BYTES;
use super::super::row;
use super::{Csv, StagingIssue, StagingRowWitness};

pub(super) fn complete(
    csv: &mut Csv<'_>,
    template: StagingRowWitness,
    role: &[u8],
    emit: &mut dyn FnMut(&StagingRowWitness) -> Result<(), StagingIssue>,
) -> Result<(u64, [u8; 32]), StagingIssue> {
    let mut previous = [0; LINE_BYTES];
    let mut previous_len = 0;
    let mut count = 0u64;
    let mut chain = [0; 32];
    while let Some(line) = csv.next_line()? {
        if previous_len != 0 && &previous[..previous_len] >= line.full() {
            return Err(StagingIssue::Unknown);
        }
        let fields = row::fields(&line, template.profile, role)?;
        let witness = row::record(template, count, fields, &mut chain);
        emit(&witness)?;
        previous[..line.full().len()].copy_from_slice(line.full());
        previous_len = line.full().len();
        count = count.checked_add(1).ok_or(StagingIssue::Unknown)?;
    }
    if count == 0 {
        return Err(StagingIssue::Unknown);
    }
    Ok((count, chain))
}
