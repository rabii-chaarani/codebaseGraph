use super::{invalid, marker, observe_direct, DirectDisposition, DirectLayout, NativeError};
use crate::storage::{
    layout::generation::file_evidence::stamp::stamp,
    locks::{FileIdentity, FixedFileStamp, RootedDirectory},
};
use std::fs::File;
type Result<T> = std::result::Result<T, NativeError>;
use marker::{
    bound_header,
    codec::{
        header::Header,
        record::{Phase, Record},
    },
    component, root_anchor,
    slots::{append::append_record, last_record},
};
pub(in crate::storage::maintenance::lifecycle) struct Pair {
    pub(in crate::storage::maintenance::lifecycle) parent: RootedDirectory,
    file: File,
    header: Header,
    record: Record,
}

impl Pair {
    pub(in crate::storage::maintenance::lifecycle) fn open(layout: &DirectLayout) -> Result<Self> {
        let disposition = observe_direct(layout)?;
        let parent = root_anchor(layout, true)?;
        let (name, key) = component(layout);
        let mut file = parent.open_existing(&name)?;
        let header = bound_header(&parent, layout, &mut file, key)?
            .ok_or_else(|| invalid("unbound Direct retirement"))?;
        let record = last_record(&mut file, header)?
            .ok_or_else(|| invalid("missing Direct retirement record"))?;
        if !matches!(
            (disposition, record.phase),
            (DirectDisposition::Active, Phase::Active)
                | (DirectDisposition::Retiring, Phase::Retiring)
        ) {
            return Err(invalid("Direct retirement state not eligible"));
        }
        Ok(Self {
            parent,
            file,
            header,
            record,
        })
    }

    pub(in crate::storage::maintenance::lifecycle) fn manifest(&self) -> Result<FixedFileStamp> {
        let observed = stamp(&self.parent.open_readonly_file(b"manifest.json")?)?;
        if observed.identity() != self.record.manifest
            || (self.record.phase == Phase::Retiring
                && observed.binding_digest() != self.record.incarnation)
        {
            return Err(invalid("Direct manifest replaced"));
        }
        Ok(observed)
    }

    pub(in crate::storage::maintenance::lifecycle) fn current(
        &self,
        layout: &DirectLayout,
    ) -> Result<()> {
        let next = Self::open(layout)?;
        if next.header.control != self.header.control
            || next.header.nonce != self.header.nonce
            || next.record != self.record
            || !matches!(layout.journal_path().symlink_metadata(), Err(e) if e.kind()==std::io::ErrorKind::NotFound)
        {
            return Err(invalid("Direct retirement binding changed"));
        }
        Ok(())
    }
    pub(in crate::storage::maintenance::lifecycle) fn retiring(&self) -> bool {
        self.record.phase == Phase::Retiring
    }

    pub(in crate::storage::maintenance::lifecycle) fn database(&self) -> FileIdentity {
        self.record.database
    }

    pub(in crate::storage::maintenance::lifecycle) fn start(
        &mut self,
        manifest: FixedFileStamp,
    ) -> Result<()> {
        if !self.retiring() {
            // Bind the surviving file across an interrupted pair removal.
            self.record.incarnation = manifest.binding_digest();
            self.append(Phase::Retiring)?;
        }
        Ok(())
    }

    pub(in crate::storage::maintenance::lifecycle) fn finish(&mut self) -> Result<()> {
        self.append(Phase::Retired)
    }
    fn append(&mut self, phase: Phase) -> Result<()> {
        self.record.phase = phase;
        append_record(&mut self.file, self.header, self.record)?;
        self.record.generation += 1;
        self.parent.sync_namespace()?;
        Ok(())
    }
}
