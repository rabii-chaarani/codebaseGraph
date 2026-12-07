pub(super) mod durability;
mod removal;
mod validate;

pub(super) use removal::{remove_if_safe, remove_if_safe_if_present};
pub(super) use validate::{ensure_not_symlink, ensure_regular_file};
