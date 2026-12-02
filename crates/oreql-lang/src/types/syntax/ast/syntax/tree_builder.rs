use crate::types::TextRange;
use crate::types::syntax::ast::OreqlSyntaxKind;

use super::node::{NO_PARENT, RawSyntaxNode, RawSyntaxNodeMultiArena};
use super::{ChildrenSpan, OreqlSyntaxNode, OreqlSyntaxNodeId, OreqlSyntaxTree, SyntaxNodeData};

pub struct SyntaxTreeBuilder {
  tree: OreqlSyntaxTree,
  /// Scratch stack of direct child indices
  scratch: Vec<u32>,
  /// Stack of (kind, scratch_start) for open nodes
  stack: Vec<(OreqlSyntaxKind, usize)>,
}

impl SyntaxTreeBuilder {
  pub fn new() -> Self {
    Self {
      tree: OreqlSyntaxTree {
        nodes: RawSyntaxNodeMultiArena::new(),
        children: Vec::new(),
        root: RawSyntaxNode::from_index(0),
      },
      scratch: Vec::new(),
      stack: Vec::new(),
    }
  }

  /// Push a token (leaf node)
  #[inline]
  pub fn push_token(&mut self, kind: OreqlSyntaxKind, text_range: TextRange) -> OreqlSyntaxNodeId {
    let data = SyntaxNodeData { text_range };
    let node = self.tree.nodes.push(kind, data, NO_PARENT);
    self.scratch.push(node.index());
    OreqlSyntaxNodeId::from_index(node.index())
  }

  /// Save the current scratch position for retroactive wrapping via `start_node_at`
  #[inline]
  pub fn checkpoint(&self) -> usize {
    self.scratch.len()
  }

  /// Begin a new internal node at the current scratch position
  #[inline]
  pub fn start_node(&mut self, kind: OreqlSyntaxKind) {
    self.stack.push((kind, self.scratch.len()));
  }

  /// Begin a new internal node at a previously saved checkpoint position
  #[inline]
  pub fn start_node_at(&mut self, checkpoint: usize, kind: OreqlSyntaxKind) {
    self.stack.push((kind, checkpoint));
  }

  /// Finish the current internal node
  #[inline]
  pub fn finish_node(&mut self, kind: OreqlSyntaxKind) -> OreqlSyntaxNodeId {
    let (started_kind, scratch_start) = self.stack.pop().expect("no matching start_node");
    debug_assert_eq!(
      kind, started_kind,
      "finish_node kind does not match start_node kind"
    );

    // Flush direct children from scratch to children vector
    let children_start = self.tree.children.len() as u32;
    let children_length = (self.scratch.len() - scratch_start) as u32;
    self
      .tree
      .children
      .extend_from_slice(&self.scratch[scratch_start..]);
    self.scratch.truncate(scratch_start);

    // Push the internal node
    let data = SyntaxNodeData {
      children_span: ChildrenSpan {
        start: children_start,
        length: children_length,
      },
    };
    let node = self.tree.nodes.push(kind, data, NO_PARENT);

    // Set parent for all direct children
    let node_index = node.index();
    for position in children_start..(children_start + children_length) {
      let child_index = self.tree.children[position as usize];
      let child = RawSyntaxNode::from_index(child_index);
      child.set_parent(&mut self.tree.nodes, node_index);
    }

    // This node is now a direct child of its parent
    self.scratch.push(node_index);
    OreqlSyntaxNodeId::from_index(node.index())
  }

  /// Get a borrowed syntax node view by id
  #[inline]
  pub fn get_node(&self, id: OreqlSyntaxNodeId) -> OreqlSyntaxNode<'_> {
    self.tree.node(id)
  }

  /// Finish building and return the syntax tree
  pub fn finish(mut self) -> OreqlSyntaxTree {
    assert!(self.stack.is_empty(), "unclosed nodes remain");
    let root = RawSyntaxNode::from_index(self.tree.nodes.len() - 1);
    self.tree.root = root;
    self.tree
  }
}

impl Default for SyntaxTreeBuilder {
  fn default() -> Self {
    Self::new()
  }
}
