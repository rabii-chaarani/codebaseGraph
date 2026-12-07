#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ManagedJanitorStage {
    #[cfg(test)]
    PreviousRetirementMarker,
    PublishedRunJournal,
    TerminalRunRemoval,
    #[cfg(test)]
    GenerationEnumeration,
    #[cfg(test)]
    RetiredGenerationRemoval,
    GenerationDisposition,
}
impl ManagedJanitorStage {
    pub(crate) fn reason(self) -> &'static str {
        // The health API exposes these stable reason codes.
        match self {
            #[cfg(test)]
            Self::PreviousRetirementMarker => "managed_previous_retirement_pending",
            Self::PublishedRunJournal => "managed_run_journal_pending",
            Self::TerminalRunRemoval => "managed_run_cleanup_pending",
            #[cfg(test)]
            Self::GenerationEnumeration => "managed_generation_observation_pending",
            #[cfg(test)]
            Self::RetiredGenerationRemoval => "managed_generation_cleanup_pending",
            Self::GenerationDisposition => "managed_generation_disposition_pending",
        }
    }
}
