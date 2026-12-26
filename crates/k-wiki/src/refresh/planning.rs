use super::*;
pub(super) fn plans(
    pending: BTreeMap<String, BTreeSet<String>>,
    dependencies: &BTreeMap<String, BundleDependencyIndex>,
) -> Vec<BundleRefreshPlan> {
    let mut bundles = pending
        .into_iter()
        .map(|(bundle_id, changed_paths)| {
            let changed_paths = changed_paths.into_iter().collect::<Vec<_>>();
            let invalidation = dependencies
                .get(&bundle_id)
                .map(|index| index.invalidate_paths(changed_paths.iter().map(|path| path.as_str())))
                .unwrap_or_default();

            BundleRefreshPlan {
                bundle_id,
                changed_paths,
                invalidation,
            }
        })
        .collect::<Vec<_>>();

    bundles.sort_by(|left, right| left.bundle_id.cmp(&right.bundle_id));

    bundles
}
