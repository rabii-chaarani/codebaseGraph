use super::{ProjectionScan, ScalarProjection};
use {
    crate::storage::maintenance::collection::json::TokenKind,
    crate::storage::maintenance::inspection::projection::ProjectionFailure,
};

impl ProjectionScan {
    pub(in crate::storage::maintenance::inspection::projection::config::project::scan) fn require_root(
        &mut self,
        kind: TokenKind,
    ) -> Result<(), ProjectionFailure> {
        if !self.root {
            if kind != TokenKind::ObjectStart {
                return Err(ProjectionFailure::InvalidObject);
            }
            self.root = true;
        }
        Ok(())
    }

    pub(in crate::storage::maintenance::inspection::projection::config::project::scan) fn advance(
        &mut self,
        kind: TokenKind,
    ) -> Result<(), ProjectionFailure> {
        match kind {
            TokenKind::ObjectStart | TokenKind::ArrayStart => self.depth += 1,
            TokenKind::ObjectEnd | TokenKind::ArrayEnd => {
                self.depth = self
                    .depth
                    .checked_sub(1)
                    .ok_or(ProjectionFailure::InvalidObject)?;
            }
            _ => {}
        }
        Ok(())
    }

    pub(in crate::storage::maintenance::inspection::projection::config::project::scan) fn finish(
        self,
    ) -> Result<[ScalarProjection; 5], ProjectionFailure> {
        if !self.root || self.depth != 0 {
            return Err(ProjectionFailure::InvalidObject);
        }
        Ok(self.fields)
    }
}
