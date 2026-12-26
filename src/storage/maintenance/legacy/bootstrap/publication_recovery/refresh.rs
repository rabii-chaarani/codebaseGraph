use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use {
    crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyStagingScope,
    crate::storage::maintenance::legacy::bootstrap::PreparedSourceObservation,
};

// Both scopes observe the same three controls under different layout paths.
macro_rules! publication_observation {
    ($scope:ty, $($root:ident).+, $($controls:ident).+) => {
        impl $scope {
            pub(crate) fn publication_recovery_pending(&self) -> bool {
                self.observation.as_ref().is_some_and(|observation| observation.recovery.is_some())
            }

            pub(crate) fn refresh_publication_recovery(
                &mut self,
                memory: &CleanupMemory,
                owner: Option<&LegacySourceOwner>,
            ) -> Result<bool, FixedControlError> {
                self.observation = PreparedSourceObservation::read(
                    &self.$($root).+,
                    &self.$($controls).+,
                    owner.map(|owner| owner.owner.file()),
                    memory,
                )?;
                Ok(self.publication_recovery_pending())
            }
        }
    };
}

publication_observation!(PreparedLegacyScope, location.root, paths.controls);
publication_observation!(PreparedLegacyStagingScope, root, paths);
