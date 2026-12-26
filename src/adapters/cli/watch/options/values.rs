use super::*;
pub(super) fn backend(args: &[String], index: usize) -> Result<WatchBackend, String> {
    let value = args
        .get(index + 1)
        .ok_or_else(|| "--watch-backend requires auto, native, or poll".to_string())?;
    WatchBackend::parse(value)
}
pub(super) fn number<T: std::str::FromStr>(args: &[String], index: usize) -> Result<T, String>
where
    T::Err: std::fmt::Display,
{
    let name = &args[index];
    args.get(index + 1)
        .ok_or_else(|| format!("{name} requires an integer"))?
        .parse()
        .map_err(|error| format!("{name} must be an integer: {error}"))
}
