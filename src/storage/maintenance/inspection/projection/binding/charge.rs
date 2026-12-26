use crate::storage::maintenance::collection::budget::ResourceLimit;

/// Reserve a conservative envelope for actual native path allocations and
/// transient joins. Long-path support does not require charging every short
/// selector as a maximum-length Windows path, repeatedly, in the same account.
pub(in crate::storage) fn path_charge<'a>(
    paths: impl IntoIterator<Item = &'a std::path::Path>,
    copies: usize,
    owner: usize,
) -> Result<usize, ResourceLimit> {
    paths.into_iter().try_fold(
        owner
            .checked_add(4096)
            .ok_or(ResourceLimit::ArithmeticOverflow)?,
        |total, path| {
            path.as_os_str()
                .as_encoded_bytes()
                .len()
                .checked_add(512)
                .and_then(|bytes| bytes.checked_mul(2))
                .and_then(|bytes| bytes.checked_mul(copies))
                .and_then(|bytes| total.checked_add(bytes))
                .ok_or(ResourceLimit::ArithmeticOverflow)
        },
    )
}
