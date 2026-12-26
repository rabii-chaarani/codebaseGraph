use super::super::super::super::{
    invalid, open_fixed_control, AdmissionError, FixedControlScratch, Kind, Path, Problem,
};
use super::{Entry, PublisherBinding, Slots};

pub(super) fn observe(
    path: &Path,
    publisher: &PublisherBinding,
    scratch: &mut FixedControlScratch,
) -> Result<Slots, AdmissionError> {
    let selector = Entry::prepare(
        path.join(".publication.selector"),
        Kind::File,
        false,
        scratch,
    )?;
    let (data, data_files) = open_data(path, scratch)?;
    if selector.stamp.unwrap().identity() != publisher.selector
        || data
            .iter()
            .map(|entry| entry.stamp.unwrap().identity())
            .ne(publisher.data)
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(Slots {
        selector,
        data,
        data_files,
    })
}

fn open_data(
    path: &Path,
    scratch: &mut FixedControlScratch,
) -> Result<([Entry; 2], [std::fs::File; 2]), AdmissionError> {
    let data = [
        Entry::prepare(path.join(".publication.data0"), Kind::File, false, scratch)?,
        Entry::prepare(path.join(".publication.data1"), Kind::File, false, scratch)?,
    ];
    let data_files = [
        open_fixed_control(&data[0].path, Kind::File, true, scratch)?,
        open_fixed_control(&data[1].path, Kind::File, true, scratch)?,
    ];
    Ok((data, data_files))
}
