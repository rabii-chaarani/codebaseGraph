use crate::storage::locks::FileIdentity;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Fault names identify exact post-effect interruption boundaries.
#[allow(clippy::enum_variant_names)]
pub(super) enum Cut {
    AfterDetach,
    AfterUnlink,
    AfterRootRemoval,
    AfterDurableDone,
}
thread_local! { static CUT: std::cell::Cell<Option<(FileIdentity, Cut)>> = const { std::cell::Cell::new(None) }; }
pub(super) struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        CUT.with(|slot| slot.set(None));
    }
}
pub(super) fn arm(root: FileIdentity, cut: Cut) -> Guard {
    CUT.with(|slot| slot.set(Some((root, cut))));
    Guard
}
pub(super) fn reach(root: FileIdentity, cut: Cut) {
    CUT.with(|slot| {
        if slot.get() == Some((root, cut)) {
            slot.set(None);
            panic!("actual generation durable cut: {cut:?}");
        }
    });
}
