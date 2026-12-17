use super::*;
pub(super) fn refresh_freshness(facts: &RefreshHealthFacts<'_>, now_unix_ms: u128) -> &'static str {
    if !facts.available() {
        return "unknown";
    }
    if facts.pending {
        return "pending";
    }
    let (Some(dirty), Some(reconciled), Some(last_success)) = (
        facts.dirty_epoch,
        facts.reconciled_epoch,
        facts.last_success,
    ) else {
        return "unknown";
    };
    if reconciled < dirty {
        return "pending";
    }
    if last_success > now_unix_ms {
        return "unknown";
    }
    if let Some(interval) = facts.interval_unix_ms {
        if now_unix_ms > last_success.saturating_add(interval) {
            return "overdue";
        }
    }
    "current"
}
