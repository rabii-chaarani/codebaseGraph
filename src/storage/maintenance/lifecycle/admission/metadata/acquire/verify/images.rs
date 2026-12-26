use super::super::super::super::{invalid, Problem};
use super::{AdmissionError, File, MutationGrant, PreparedPrivateMetadata};
use crate::storage::locks::read_fixed_range;
use crate::storage::maintenance::lifecycle::controls::{SELECTOR_BYTES, SLOT_BYTES};

pub(super) fn verify(
    owner: &mut PreparedPrivateMetadata,
    selector: &File,
    grant: &mut MutationGrant,
) -> Result<(), AdmissionError> {
    for (index, file) in owner.data_files.iter().enumerate() {
        owner.data[index].stamp.unwrap().recheck(file)?;
        let begin = index * SLOT_BYTES;
        matched(
            file,
            &owner.images.as_slice()[begin..begin + SLOT_BYTES],
            &mut owner.read.as_mut_slice()[..SLOT_BYTES],
            grant,
        )?;
    }
    matched(
        selector,
        &owner.images.as_slice()[2 * SLOT_BYTES..],
        &mut owner.read.as_mut_slice()[..SELECTOR_BYTES],
        grant,
    )
}

fn matched(
    file: &File,
    expected: &[u8],
    read: &mut [u8],
    grant: &mut MutationGrant,
) -> Result<(), AdmissionError> {
    grant.take_entry()?;
    read_fixed_range(file, 0, read)?;
    if read != expected {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
