pub(super) struct Effect {
    pub(super) mutated: u64,
    pub(super) reclaimed: u64,
}
impl Effect {
    pub(super) const BOOKKEEPING: Self = Self {
        mutated: 0,
        reclaimed: 0,
    };
    pub(super) const CHANGED: Self = Self {
        mutated: 1,
        reclaimed: 0,
    };
    pub(super) const RECLAIMED: Self = Self {
        mutated: 1,
        reclaimed: 1,
    };
}
