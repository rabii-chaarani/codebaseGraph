mod link;

use super::{
    name::{checked_fifo_name, WRITERS_FIFO},
    CreatedContainmentFifo, CreatedFifoPin,
};
use crate::storage::locks::rooted::RootedDirectory;

impl RootedDirectory {
    pub(crate) fn pin_created_containment_fifo(
        &self,
        created: &CreatedContainmentFifo,
        registry: &Self,
        pin_name: &[u8],
    ) -> std::io::Result<CreatedFifoPin> {
        let id = link::link_pin(self, created, registry, pin_name)?;
        self.open_pinned_fifo(WRITERS_FIFO, id, 2)?;
        let file = registry.open_pinned_fifo(pin_name, id, 2)?;
        self.sync_namespace()?;
        registry.sync_namespace()?;
        Ok(CreatedFifoPin { file })
    }
}
