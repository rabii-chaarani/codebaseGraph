use super::*;
pub(super) fn write_json(path: &Path, value: &impl Serialize) -> Result<(), String> {
    write_private_json(path, value)
}
/// Capability-bearing JSON must be private from the instant its file exists.
pub(crate) fn write_private_json(path: &Path, value: &impl Serialize) -> Result<(), String> {
    write_private_json_recorded(path, value).map(|_| ())
}
/// Actual creator/accepted-byte/rename evidence, suitable for a caller's
/// prebound known-metadata record. This never attests an observed old file.
pub(crate) fn write_private_json_recorded(
    path: &Path,
    value: &impl Serialize,
) -> Result<
    Option<crate::storage::maintenance::lifecycle::controls::WorkspaceControlPublication>,
    String,
> {
    let temp = path.with_extension(format!("{}.tmp", random_id()?));
    let fresh = FreshLifecycleFile::create(&temp)?;

    let cleanup = temporary::identify(&fresh, &temp);
    let mut file = tracked::bind(fresh, path);
    let result =
        tracked::stream(&mut file, value).and_then(|()| file.publish_recorded(path).map_err(err));
    if result.is_err() {
        temporary::remove(cleanup, &temp);
    }
    result
}
/// Exclusive direct output for a fresh worker request. Serialization remains
/// streamed through a bounded buffer; the canonical collision is preserved.
pub(crate) fn write_private_json_new(path: &Path, value: &impl Serialize) -> Result<(), String> {
    let fresh = FreshLifecycleFile::create(path)?;
    let mut file = tracked::bind(fresh, path);
    tracked::stream(&mut file, value)?;
    file.finish_created().map_err(err)
}
