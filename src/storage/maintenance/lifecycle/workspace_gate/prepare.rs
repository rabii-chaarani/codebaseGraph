mod assemble;
mod authority;
mod budget;
mod inspect;
mod intent;
mod result;
mod site;

mod entry;

#[cfg(test)]
pub(crate) use entry::prepare_workspace_root_removal;
pub(crate) use entry::prepare_workspace_root_removal_boxed;
