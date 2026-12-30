mod activation;
mod durability;
mod promote;
mod ready;
mod session;
pub(super) mod transaction;

use crate::error::NativeError;

#[derive(Debug)]
pub(super) struct PublicationFailure {
    pub(super) source: NativeError,
    #[cfg(test)]
    pub(super) may_have_effects: bool,
}
impl PublicationFailure {
    pub(super) fn before(source: NativeError) -> Self {
        Self {
            source,
            #[cfg(test)]
            may_have_effects: false,
        }
    }
    fn ambiguous(source: NativeError) -> Self {
        // Any possible namespace change means recovery still needs this journal.
        Self {
            source,
            #[cfg(test)]
            may_have_effects: true,
        }
    }
}
