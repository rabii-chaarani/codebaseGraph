#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct GenerationReport {
    pub(crate) inspected: u64,
    #[cfg(test)]
    pub(crate) final_generations: u64,
    pub(crate) unknown: u64,
    #[cfg(test)]
    pub(crate) active: u64,
    #[cfg(test)]
    pub(crate) category_complete: bool,
}
