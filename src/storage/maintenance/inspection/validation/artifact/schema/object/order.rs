mod scan;

#[derive(Default)]
pub(super) struct Seen {
    present: u64,
    previous: Option<usize>,
}
