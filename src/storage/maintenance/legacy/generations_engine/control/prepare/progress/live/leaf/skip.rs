use crate::storage::maintenance::legacy::generations_engine::{
    control::Control, LegacyNativeScope, CACHE, INSPECT, NAMES, ROOT,
};

pub(super) fn advance(mode: LegacyNativeScope, control: &mut Control) -> bool {
    if usize::from(control.index) >= NAMES.len() {
        if mode.is_direct() {
            control.stage = INSPECT;
            control.index = CACHE;
            control.key = [0; 32];
            control.cache_started = false;
        } else {
            control.stage = ROOT;
        }
        return true;
    }
    if mode.is_direct() && matches!(control.index, 2 | 3 | 12 | 13) {
        control.index += 1;
        return true;
    }
    false
}
