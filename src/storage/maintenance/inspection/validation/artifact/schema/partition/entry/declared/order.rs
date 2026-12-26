use super::{Declaration, ValidationIssue};
use std::cmp::Ordering;
impl Declaration {
    fn validate(self, order: Ordering) -> Result<(), ValidationIssue> {
        match self {
            Self::Id if order == Ordering::Greater => Err(ValidationIssue::RawRowsDiffer),
            Self::Type if order != Ordering::Less => Err(ValidationIssue::NonProducer),
            _ => Ok(()),
        }
    }
}

#[test]
fn repeated_ids_and_repeated_type_keys_have_different_ordering_rules() {
    assert!(Declaration::Id.validate(Ordering::Equal).is_ok());
    assert!(matches!(
        Declaration::Type.validate(Ordering::Equal),
        Err(ValidationIssue::NonProducer)
    ));
    assert!(matches!(
        Declaration::Id.validate(Ordering::Greater),
        Err(ValidationIssue::RawRowsDiffer)
    ));
}

use crate::storage::maintenance::inspection::validation::{compare, ByteSource, Span};
pub(super) fn check<S: ByteSource + ?Sized>(
    form: Declaration,
    source: &S,
    previous: Option<Span>,
    id: Span,
) -> Result<(), ValidationIssue> {
    if let Some(last) = previous {
        form.validate(compare(source, last, id)?)?;
    }
    Ok(())
}
