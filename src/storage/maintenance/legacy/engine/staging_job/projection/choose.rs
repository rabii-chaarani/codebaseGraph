use super::super::super::{staging, FixedControlError, RootedDirectory};

pub(in crate::storage::maintenance::legacy::engine) fn next_staging_payload(
    root: &RootedDirectory,
    previous: Option<&[u8]>,
) -> Result<([u8; 255], usize), FixedControlError> {
    let mut chosen = [0; 255];
    let mut chosen_len = 0usize;
    let mut scratch = [0; 4096];
    root.visit_entries(&mut scratch, &mut |name| {
        if staging::staging_profile(name).is_none()
            || previous.is_some_and(|previous| name <= previous)
            || chosen_len > 0 && name >= &chosen[..chosen_len]
        {
            return Ok(());
        }
        chosen[..name.len()].copy_from_slice(name);
        chosen_len = name.len();
        Ok(())
    })?;
    Ok((chosen, chosen_len))
}
