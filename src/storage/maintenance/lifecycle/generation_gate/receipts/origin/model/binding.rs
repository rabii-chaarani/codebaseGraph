use crate::storage::maintenance::lifecycle::generation_gate::receipts::final_record::source::FinalSource;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::owner::OriginOwner;

use super::Origin;

impl Origin {
    pub(crate) fn owner(&self) -> OriginOwner {
        OriginOwner {
            managed: self.managed,
            scope: self.scope,
            writer: self.writer,
        }
    }
}

impl Origin {
    pub(crate) fn final_source(&self) -> FinalSource {
        FinalSource {
            generation: self.generation,
            generation_len: self.generation_len,
            directory: self.directory,
            managed: self.managed,
            receipt: self.receipt,
        }
    }
}
