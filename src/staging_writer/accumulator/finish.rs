use super::{output::*, records::*, StagingAccumulator};
use crate::error::NativeError;
use crate::staging_writer::{
    files::create_staging_directory, merge::*, result::StagingResult, rows::*, spill::*,
};
use std::fs;
mod connectors;
mod distinct;
mod edges;
mod join;
mod nodes;
mod prepare;
mod resolve;
mod result;
mod tables;
mod working_files;
use tables::Tables;
use working_files::WorkingFiles;
impl StagingAccumulator {
    pub(crate) fn finish(mut self) -> Result<StagingResult, NativeError> {
        let raw = self.prepare()?;
        let files = WorkingFiles::new(self.run_workspace.path());
        let (nodes, endpoints) = nodes::stage(&self, &files, raw)?;
        let resolved = resolve::resolve(&self, &files, endpoints)?;
        let (edges, connectors) = edges::stage(&self, &files, resolved)?;
        let written = connectors::write(&self, connectors)?;
        Ok(result::assemble(&mut self, nodes, edges, written))
    }
}
mod connections;
mod pairs;
mod resolution;

mod collapse;
mod dispatch;
mod edge;
mod groups;
mod kind;
mod node;
use collapse::merge_staged_rows;
use groups::{Groups, Outputs};
#[cfg(test)]
#[test]
fn endpoint_resolution_rejects_wrong_side() {
    let endpoint = ResolvedEndpoint {
        relation: "r".into(),
        edge_id: "e".into(),
        side: EndpointSide::Target,
        node_type: "T".into(),
    };
    assert!(resolution::check(endpoint, "r", "e", EndpointSide::Source)
        .unwrap_err()
        .to_string()
        .contains("inconsistent source"));
}
#[cfg(test)]
#[test]
fn duplicate_node_types_keep_the_first_table() {
    let dir = std::env::temp_dir().join(format!(
        "staging-group-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let path = dir.join("types");
    let mut types = RecordFileWriter::create(&path, Default::default()).unwrap();
    let mut g = groups::Groups::default();
    for table in ["A", "B"] {
        g.add_type(&mut types, "id".into(), table.into()).unwrap();
    }
    g.flush_type(&mut types).unwrap();
    types.finish().unwrap();
    assert_eq!(g.count, 1);
    let mut reader = RecordFileReader::<ResolvedNodeType>::open(&path).unwrap();
    assert_eq!(reader.next().unwrap().unwrap().table, "A");
    assert!(reader.next().unwrap().is_none());
    drop(reader);
    fs::remove_dir_all(dir).unwrap();
}
#[cfg(test)]
#[test]
fn intermediate_tables_are_confined_to_the_run_directory() {
    let root = std::path::Path::new("example-run");
    let files = WorkingFiles::new(root);
    assert_eq!(files.merged, root.join("merged-edges.bin"));
    assert_eq!(files.types, root.join("node-types.bin"));
}
