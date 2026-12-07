use super::{Input, Ordering, ReplayWitnesses, ValidationIssue, WitnessTable};

pub(super) fn accept<R: ReplayWitnesses + ?Sized>(
    input: &Input<'_, R>,
    table: &WitnessTable<R::Key>,
    key: (u64, R::Key),
    lower: Option<(u64, R::Key)>,
    selected: usize,
) -> Result<bool, ValidationIssue> {
    if let Some(lower) = lower {
        if input.order(key, lower)? != Ordering::Greater {
            return Ok(false);
        }
    }
    for index in 0..selected {
        table.probe()?;
        let (domain, existing) = table.get(index).address();
        if domain == key.0 && input.equal(existing, key.1)? {
            return Ok(false);
        }
    }
    Ok(true)
}
