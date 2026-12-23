use std::collections::BTreeSet;

pub(super) type Part = (u64, u64, u64);

pub(super) fn estimate(volume: u64, parts: &[Part]) -> Option<u64> {
    let mut seen = BTreeSet::new();
    let total = parts
        .iter()
        .filter(|&&(device, id, _)| device == volume && seen.insert(id))
        .try_fold(0u64, |bytes, (_, _, size)| bytes.checked_add(*size))?;
    (!seen.is_empty()).then_some(total)
}

pub(super) fn diagnostic(
    phase: &str,
    available: Option<u64>,
    prior: Option<u64>,
) -> Option<String> {
    let status = match (available, prior) {
        (Some(free), Some(required)) if free >= required => return None,
        (Some(_), Some(_)) => "low space",
        _ => "estimate unknown",
    };
    let value = |n: Option<u64>| n.map_or_else(|| "unknown".to_owned(), |v| v.to_string());
    Some(format!("rebuild disk {status}, phase={phase}, available_bytes={}, previous_output_allocated_bytes={}, temporary_bytes=unknown",value(available),value(prior)))
}

#[cfg(test)]
mod tests;
