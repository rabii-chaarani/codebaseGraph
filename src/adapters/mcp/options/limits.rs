pub(super) fn positive<T>(value: &str, option: &str) -> Result<T, String>
where
    T: std::str::FromStr + From<u8> + PartialOrd,
{
    value
        .parse::<T>()
        .ok()
        .filter(|value| *value > T::from(0))
        .ok_or_else(|| format!("{option} must be a positive integer"))
}
