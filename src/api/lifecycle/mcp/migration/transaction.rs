use super::*;
use serde_json::json;
mod files;
use files::{backup, publish};

pub(super) fn commit(changes: &[Change], service: service::Retirement) -> Result<Value, String> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(error)?
        .as_nanos();
    let backups = changes
        .iter()
        .chain(service.change())
        .map(|c| backup(c, stamp))
        .collect::<Result<Vec<_>, _>>()?;
    for (index, change) in changes.iter().enumerate() {
        if let Err(problem) = publish(change, &change.before, &change.after) {
            let failures = rollback(&changes[..index]);
            return Err(format!(
                "{problem}. Rollback failures {failures:?}. Backups {backups:?}"
            ));
        }
    }
    if let Err(problem) = service.retire() {
        let failures = rollback(changes);
        return Err(format!("{problem}. Check the v4 service before restarting clients. Rollback failures {failures:?}. Backups {backups:?}"));
    }
    Ok(
        json!({"action":"migrated","backups":backups,"service":service.change().map(|c|&c.path),"verified":true}),
    )
}
fn rollback(changes: &[Change]) -> Vec<String> {
    changes
        .iter()
        .rev()
        .filter_map(|c| publish(c, &c.after, &c.before).err())
        .collect()
}
