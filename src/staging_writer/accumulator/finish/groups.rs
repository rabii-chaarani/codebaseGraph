use super::*;

#[derive(Default)]
pub(super) struct Groups {
    pub node: Option<(String, String, NodeStagedRow)>,
    pub edge: Option<(String, String, EdgeStagedRow)>,
    pub kind: Option<(String, String)>,
    pub count: usize,
}
pub(super) struct Outputs<'a> {
    pub nodes: &'a mut JsonTableSink,
    pub edges: &'a mut RecordFileWriter<MergedEdge>,
    pub types: &'a mut RecordFileWriter<ResolvedNodeType>,
    pub endpoints: &'a mut SortedSpool<EndpointRequest>,
}
