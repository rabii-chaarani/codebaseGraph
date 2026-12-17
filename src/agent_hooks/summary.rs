use super::*;
pub(super) fn report(plan: Vec<Change>, dry_run: bool, install: bool) -> Value {
    let changed = plan.iter().any(|change| change.rendered.is_some());
    let action = if !changed {
        "unchanged"
    } else if dry_run {
        "dry_run"
    } else if install {
        "updated"
    } else {
        "removed"
    };
    let results = plan
        .into_iter()
        .map(|change| detail(change, dry_run, install))
        .collect::<Vec<_>>();
    json!({"action":action,"clients":results,"managed_id":MANAGED_ID})
}
fn detail(change: Change, dry_run: bool, install: bool) -> Value {
    let changed = change.rendered.is_some();
    let verification = if install {
        "managed_handlers_present"
    } else if changed {
        "managed_handlers_removed"
    } else {
        "managed_handlers_absent"
    };
    json!({
    "client":change.client.id(),
    "action":if dry_run && changed{"dry_run"}else{change.action},
    "path":change.path,
    "verification":verification,
    "restart_required": install || changed,
    "restart_instructions":reload_instructions(change.client),
    "trust_required":install
    })
}
