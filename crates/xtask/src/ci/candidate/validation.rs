use super::candidate_version;

pub(super) fn validate(
    versions: &[(&str, String)],
    expected_version: Option<&str>,
) -> Result<String, String> {
    let version = versions[0].1.to_string();
    let (_, version_parts) = candidate_version(&version)?;
    for (identity, value) in versions {
        if value != &version {
            return Err(format!(
                "{identity} version {value:?} does not match {version:?}"
            ));
        }
        candidate_version(value)?;
    }
    if let Some(expected) = expected_version {
        let (_, expected_parts) = candidate_version(expected)?;
        if expected_parts != version_parts {
            return Err(format!(
                "selected release version {expected:?} does not match source {version:?}"
            ));
        }
    }

    Ok(version)
}
