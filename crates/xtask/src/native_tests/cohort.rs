use super::Cohort;
impl Cohort {
    pub(super) fn requires_preflight(self, target: super::NativeTarget) -> bool {
        target == super::NativeTarget::WindowsX86_64 && matches!(self, Self::All | Self::Unit)
    }
    pub(super) fn parse(value: &str) -> Result<Self, String> {
        [Self::All, Self::Unit, Self::Generation, Self::Integration]
            .into_iter()
            .find(|cohort| cohort.name() == value)
            .ok_or_else(|| format!("unsupported native test cohort: {value}"))
    }
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Unit => "unit",
            Self::Generation => "generation",
            Self::Integration => "integration",
        }
    }
}
