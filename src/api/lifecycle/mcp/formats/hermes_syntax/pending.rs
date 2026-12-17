#[derive(Default)]
pub(super) struct Pending {
    pub(super) name: Option<String>,
    command: Option<String>,
    args: Vec<String>,
    args_seen: bool,
    url: Option<String>,
}
mod field;
mod finish;
