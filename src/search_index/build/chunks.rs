use super::*;
impl StagedNodeChunks {
    pub(super) fn new(staging_dir: &Path, node_type: &str) -> Self {
        Self {
            staging_dir: staging_dir.to_path_buf(),
            stem: crate::file_names::stage_file_stem(node_type),
            index: 0,
            finished: false,
        }
    }
}

impl Iterator for StagedNodeChunks {
    type Item = PathBuf;

    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }
        let path = if self.index == 0 {
            self.staging_dir.join(format!("{}.json", self.stem))
        } else {
            self.staging_dir
                .join(format!("{}__{:06}.json", self.stem, self.index))
        };
        if !path.is_file() {
            self.finished = true;
            return None;
        }
        self.index = match self.index.checked_add(1) {
            Some(index) => index,
            None => {
                self.finished = true;
                return None;
            }
        };
        Some(path)
    }
}
