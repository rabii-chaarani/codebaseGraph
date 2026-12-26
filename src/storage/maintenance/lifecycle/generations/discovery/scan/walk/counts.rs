mod report;
mod update;

#[derive(Debug, Clone, Copy, Default)]
pub(in crate::storage::maintenance::lifecycle::generations::discovery::scan) struct Counts {
    pub(in crate::storage::maintenance::lifecycle::generations::discovery::scan) inspected: u64,
    pub(in crate::storage::maintenance::lifecycle::generations::discovery::scan) final_generations:
        u64,
    pub(in crate::storage::maintenance::lifecycle::generations::discovery::scan) unknown: u64,
    pub(in crate::storage::maintenance::lifecycle::generations::discovery::scan) active: u64,
    pub(in crate::storage::maintenance::lifecycle::generations::discovery::scan) category_complete:
        bool,
}
