use crate::storage::locks::{FixedControlError, FixedLockedFile, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::PreparedWorkspaceRemoval;

mod check;

pub(super) fn lock(
    prepared: &PreparedWorkspaceRemoval,
    root: Option<&RootedDirectory>,
    grant: &mut MutationGrant,
) -> Result<[Option<FixedLockedFile>; 3], FixedControlError> {
    let mut guards = std::array::from_fn(|_| None);
    if let Some(root) = root {
        for (slot, index) in [1usize, 2, 4].into_iter().enumerate() {
            if prepared.present_now & (1 << index) != 0 {
                let guard = check::lock(prepared, root, index, grant)?;
                guards[slot] = Some(guard);
            }
        }
    }
    Ok(guards)
}
