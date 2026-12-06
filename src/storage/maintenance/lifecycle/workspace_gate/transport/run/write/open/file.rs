use std::fs::File;

mod access;

pub(in crate::storage::maintenance::lifecycle::workspace_gate::transport::run::write) enum Opened<
    'a,
> {
    Selector(&'a File),
    Data(File),
}
