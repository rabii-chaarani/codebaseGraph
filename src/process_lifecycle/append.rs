use super::*;
pub(super) fn create_bound_private_control(path: &Path) -> Result<(), String> {
    let fresh = FreshLifecycleFile::create(path)?;
    let file = tracked::bind(fresh, path);
    file.finish_created().map_err(err)
}
/// A fresh stderr leaf is private and creation-bound before any inherited
/// writer can append. Existing caller-owned leaves are never origin-attested.
pub(super) fn open_private_append(path: &Path) -> Result<File, String> {
    if !path.try_exists().map_err(err)? {
        if let Err(error) = create_bound_private_control(path) {
            if !path.try_exists().map_err(err)? {
                return Err(error);
            }
        }
    }
    OpenOptions::new().append(true).open(path).map_err(err)
}
