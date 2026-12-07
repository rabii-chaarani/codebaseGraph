use super::super::{FixedControlError, RootAction, RootedDirectory};

pub(in super::super) fn verify(
    directory: &RootedDirectory,
    action: &RootAction,
) -> Result<(), FixedControlError> {
    let mut scratch = [0; 4096];
    let mut count = 0;
    directory.visit_entries(&mut scratch, &mut |entry| {
        count += 1;
        if count > 5
            || !action
                .controls
                .iter()
                .flatten()
                .any(|control| control.name == entry)
        {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        Ok(())
    })?;
    Ok(())
}
