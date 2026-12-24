use super::*;

pub(super) struct Branch {
    index: usize,
    remaining: usize,
    next: usize,
    end_byte: usize,
}

pub(super) struct Path(Vec<Branch>);
impl Path {
    pub(super) fn new(budget: &mut budget::Budget, count: usize) -> Result<Self> {
        Ok(Self(budget.reserve(count)?))
    }
    fn close(&mut self, nodes: &[NamedNode]) -> Result<()> {
        while let Some(branch) = self.0.last() {
            if nodes[branch.index].subtree_end > nodes.len() {
                break;
            }
            require(branch.remaining == 0)?;
            self.0.pop();
        }
        Ok(())
    }
    pub(super) fn enter(
        &mut self,
        nodes: &[NamedNode],
        node: &mut NamedNode,
        children: usize,
    ) -> Result<()> {
        self.close(nodes)?;
        if let Some(branch) = self.0.last_mut() {
            branch.attach(&nodes[branch.index], node)?;
        } else {
            require(nodes.is_empty() && node.parent.is_none())?;
            require(node.field.is_none() && node.child_index == 0)?;
        }
        self.0.push(Branch {
            index: nodes.len(),
            remaining: children,
            next: 0,
            end_byte: node.bytes.start,
        });
        Ok(())
    }
    pub(super) fn finish(mut self, nodes: &[NamedNode]) -> Result<()> {
        self.close(nodes)?;
        require(self.0.is_empty())
    }
}

impl Branch {
    fn attach(&mut self, parent: &NamedNode, node: &mut NamedNode) -> Result<()> {
        require(node.parent == Some(self.index) && self.remaining > 0)?;
        require(node.subtree_end <= parent.subtree_end)?;
        require(node.bytes.start >= self.end_byte && node.bytes.end <= parent.bytes.end)?;
        require(!node.has_error || parent.has_error)?;
        node.sibling = self.next;
        self.remaining -= 1;
        self.next += 1;
        self.end_byte = node.bytes.end;
        Ok(())
    }
}
