use crate::storage::maintenance::legacy::guard::{
    LegacyScopeKind, ADMIN_GATE, ADMIN_OWNER, ADMIN_STATE, GATE, OWNER, STAGING_GATE,
    STAGING_OWNER, STAGING_STATE, STATE,
};

pub(super) struct ControlNames {
    pub(super) gate: &'static [u8],
    pub(super) state: &'static [u8],
    pub(super) owner: &'static [u8],
}

pub(super) fn for_source(staging: bool, kind: LegacyScopeKind) -> ControlNames {
    if staging {
        return ControlNames {
            gate: STAGING_GATE,
            state: STAGING_STATE,
            owner: STAGING_OWNER,
        };
    }
    if kind == LegacyScopeKind::ManagedAdministration {
        return ControlNames {
            gate: ADMIN_GATE,
            state: ADMIN_STATE,
            owner: ADMIN_OWNER,
        };
    }
    ControlNames {
        gate: GATE,
        state: STATE,
        owner: OWNER,
    }
}
