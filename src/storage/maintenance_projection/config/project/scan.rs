mod keys;
mod state;

mod token;

use super::{CleanupMemory, File, ProjectionFailure};
use crate::storage::{
    maintenance_json::MaintenanceJsonReader,
    maintenance_projection::{config::ScalarProjection, reader::SpanReader},
};
use state::ProjectionScan;

pub(super) fn read(
    file: &File,
    memory: &CleanupMemory,
) -> Result<[ScalarProjection; 5], ProjectionFailure> {
    let end = file.metadata()?.len();
    let mut scanner = MaintenanceJsonReader::new(SpanReader::new(file, 0, end)?, memory)?;
    let mut scan = ProjectionScan::new();
    while let Some(token) = scanner.next_token()? {
        scan.accept(file, token)?;
    }
    scanner.finish()?;
    scan.finish()
}
