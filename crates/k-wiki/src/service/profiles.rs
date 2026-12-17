use super::*;
pub(super) fn validation_profile(profile: ValidationProfile) -> ConformanceProfile {
    match profile {
        ValidationProfile::Consume => ConformanceProfile::Consume,
        ValidationProfile::Conformant => ConformanceProfile::Conformant,
        ValidationProfile::Recommended => ConformanceProfile::Recommended,
    }
}
