use super::super::super::super::{open_fixed_control, AdmissionError, Entry, FixedControlScratch};
use super::super::super::pins::check;
use std::fs::File;

pub(super) fn pin(
    entries: &[Entry; 5],
    scratch: &mut FixedControlScratch,
) -> Result<[Option<File>; 5], AdmissionError> {
    let mut pins = [None, None, None, None, None];
    for (index, entry) in entries.iter().enumerate() {
        if let Some(stamp) = entry.stamp {
            let file = open_fixed_control(&entry.path, entry.kind, false, scratch)?;
            check(index, stamp, &file)?;
            pins[index] = Some(file);
        }
    }
    Ok(pins)
}
