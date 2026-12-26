use super::*;
pub(super) fn validation_profile(profile: cli::ValidationProfile) -> ValidationProfile {
    match profile {
        cli::ValidationProfile::Consume => ValidationProfile::Consume,
        cli::ValidationProfile::Conformant => ValidationProfile::Conformant,
        cli::ValidationProfile::Recommended => ValidationProfile::Recommended,
    }
}
