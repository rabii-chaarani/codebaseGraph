use crate::storage::maintenance::lifecycle::generations::discovery::report::GenerationReport;

use super::Counts;

impl Counts {
    pub(in crate::storage::maintenance::lifecycle::generations::discovery::scan) fn finish(
        self,
    ) -> GenerationReport {
        GenerationReport {
            inspected: self.inspected,
            #[cfg(test)]
            final_generations: self.final_generations,
            unknown: self.unknown,
            #[cfg(test)]
            active: self.active,
            #[cfg(test)]
            category_complete: self.category_complete,
        }
    }
}
