macro_rules! enrollment_status {
    ($scope:ty) => {
        impl $scope {
            pub(crate) fn refresh_enrollment_preparation(
                &mut self,
                memory: &CleanupMemory,
            ) -> Result<(), FixedControlError> {
                prepare(self, None, memory)
            }

            pub(crate) fn enrollment_pending(&self) -> bool {
                self.enrollment_waiting || self.birth.as_ref().is_some_and(|birth| birth.pending)
            }
        }
    };
}

mod capsule;
mod ordinary;
mod phase;
mod staging;
