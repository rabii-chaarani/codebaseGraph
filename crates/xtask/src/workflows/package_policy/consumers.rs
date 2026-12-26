use super::*;
pub(super) fn valid(release: &YamlValue) -> bool {
    let publish_assets =
        yaml_path(release, &["jobs", "publish-release-assets"]).unwrap_or(&YamlValue::Null);
    let publish_crate = yaml_path(release, &["jobs", "publish-crate"]).unwrap_or(&YamlValue::Null);
    publisher::valid(publish_assets)
        && dependencies::valid(publish_crate)
        && publication::valid(publish_crate)
        && finalize::valid(release)
}
