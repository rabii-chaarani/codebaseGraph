use super::*;

pub(super) fn open(
    root: &RootedDirectory,
    prefix_name: &[u8],
) -> Result<RootedDirectory, NativeError> {
    let prefix = match root.create_directory(prefix_name) {
        Ok(dir) => {
            root.sync_namespace()?;
            dir
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            root.open_directory(prefix_name)?
        }
        Err(error) => return Err(error.into()),
    };
    Ok(prefix)
}
