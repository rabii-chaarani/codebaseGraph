use super::Scanner;
use crate::storage::maintenance::inspection::validation::{ByteSource, Span, ValidationIssue};

mod frames;
mod string;
mod value;

impl<S: ByteSource + ?Sized> Scanner<'_, S> {
    pub(in crate::storage::maintenance::inspection::validation::artifact) fn metadata(
        &mut self,
    ) -> Result<(), ValidationIssue> {
        let mut objects = [None; 127];
        let _previous_key_floor = self
            .memory
            .reserve(std::mem::size_of::<[Option<Span>; 127]>())?;
        let mut previous = [None; 127];
        let mut frames = frames::Nesting::new(&mut objects, &mut previous);
        loop {
            let token = self.token()?;
            self.metadata_token(&mut frames, token)?;
            if frames.finished() {
                return Ok(());
            }
        }
    }
}
