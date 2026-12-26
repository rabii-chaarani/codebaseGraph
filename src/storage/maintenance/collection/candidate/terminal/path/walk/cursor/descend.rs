use super::super::super::super::super::io;
use super::super::WORKSPACE_PATH_DEPTH;
use super::{choose::Name, CandidateError, FileIdentity, RootedDirectory, Step, Walk};

impl Walk {
    pub(super) fn descend(
        &mut self,
        root: &RootedDirectory,
        depth: &mut usize,
        wanted: FileIdentity,
        name: Name,
    ) -> Result<Step, CandidateError> {
        let index = *depth;
        self.last[index] = name.bytes;
        self.lens[index] = name.len as u8;
        let child = self.open_child(root, index, &name)?;
        let path = self.path.as_mut().unwrap();
        path.names[index] = name.bytes;
        path.lengths[index] = name.len as u8;
        path.identities[index] = Some(child.identity());
        path.depth = index + 1;
        if child.identity() == wanted {
            return Ok(Step::Found);
        }
        if index + 1 < WORKSPACE_PATH_DEPTH {
            self.dirs[index] = Some(child);
            *depth += 1;
            self.last[*depth] = [0; 255];
            self.lens[*depth] = 0;
        }
        Ok(Step::Continue)
    }

    fn open_child(
        &self,
        root: &RootedDirectory,
        index: usize,
        name: &Name,
    ) -> Result<RootedDirectory, CandidateError> {
        let parent = index
            .checked_sub(1)
            .map_or(root, |parent| self.dirs[parent].as_ref().unwrap());
        parent
            .open_directory_readonly(&name.bytes[..name.len])
            .map_err(io)
    }
}
