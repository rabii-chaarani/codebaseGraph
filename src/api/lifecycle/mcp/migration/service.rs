use super::*;
mod manager;
mod manifest;
mod state;
#[cfg(test)]
mod tests;

pub(super) struct Retirement {
    manifest: Option<Change>,
    state: PathBuf,
    id: String,
    url: String,
}
mod inspect;
pub(super) use inspect::inspect;
mod retire;
