use super::*;
pub(super) fn test_process_instance() -> Result<&'static str, String> {
    static INSTANCE: OnceLock<Result<String, String>> = OnceLock::new();
    INSTANCE
        .get_or_init(|| {
            let mut bytes = [0; 32];
            getrandom::fill(&mut bytes)
                .map_err(|error| format!("failed to identify test phase process: {error}"))?;
            Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
        })
        .as_ref()
        .map(String::as_str)
        .map_err(Clone::clone)
}
