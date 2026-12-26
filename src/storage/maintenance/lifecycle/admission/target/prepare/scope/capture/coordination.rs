use super::super::super::super::super::{invalid, Problem};
use super::{open_fixed_control, AdmissionError, Entry, FixedControlScratch, Kind};
use crate::storage::locks::read_coordination_incarnation;
use std::fs::File;

pub(super) fn open(
    entry: &Entry,
    scratch: &mut FixedControlScratch,
) -> Result<Option<File>, AdmissionError> {
    let Some(stamp) = entry.stamp else {
        return Ok(None);
    };
    let file = open_fixed_control(&entry.path, Kind::File, false, scratch)?;
    stamp.recheck(&file)?;
    Ok(Some(file))
}

pub(super) fn nonce(file: Option<&File>) -> Result<(bool, [u8; 32]), AdmissionError> {
    let incarnation = file.and_then(|f| read_coordination_incarnation(f).ok().flatten());
    if let Some(nonce) = incarnation {
        return Ok((false, nonce));
    }
    let mut nonce = [0; 32];
    getrandom::fill(&mut nonce).map_err(|_| invalid(Problem::InvalidRecord))?;
    Ok((true, nonce))
}
