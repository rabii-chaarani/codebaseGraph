use super::{binding::BoundBinding, Selector, Slots};

mod load;

pub(in crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare) struct Source {
    pub(in crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare) binding:
        BoundBinding,
    pub(in crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare) selector:
        Selector,
    pub(in crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare) slots: Slots,
}
