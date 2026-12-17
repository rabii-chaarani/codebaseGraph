use crate::native_tests::Cohort;
pub(super) fn cohort(package: &str, kind: &str, name: &str) -> Option<Cohort> {
    match kind {
        "lib" | "bin" | "example" => Some(Cohort::Unit),
        "test" if package == "codebase-graph" && name == "generation_storage" => {
            Some(Cohort::Generation)
        }
        "test" | "doctest" => Some(Cohort::Integration),
        _ => None,
    }
}
