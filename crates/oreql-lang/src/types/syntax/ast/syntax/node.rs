use core::fmt;
use std::fmt::Debug;
use std::ptr;

use crate::types::TextRange;
use crate::types::syntax::ast::OreqlSyntaxKind;

/// Public handle to a node in an [`OreqlSyntaxTree`]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(transparent)]
pub struct OreqlSyntaxNodeId(RawSyntaxNode);

impl OreqlSyntaxNodeId {
  #[inline]
  pub fn from_index(index: u32) -> Self {
    Self(RawSyntaxNode::from_index(index))
  }

  #[inline]
  pub fn index(&self) -> u32 {
    self.0.index()
  }
}

/// Syntax node view
#[derive(Clone, Copy)]
pub struct OreqlSyntaxNode<'a> {
  pub id: OreqlSyntaxNodeId,
  pub tree: &'a OreqlSyntaxTree,
}

impl PartialEq for OreqlSyntaxNode<'_> {
  #[inline]
  fn eq(&self, other: &Self) -> bool {
    self.id == other.id && ptr::eq(self.tree, other.tree)
  }
}

impl Eq for OreqlSyntaxNode<'_> {}
impl Debug for OreqlSyntaxNode<'_> {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("OreqlSyntaxNode")
      .field("id", &self.id)
      .finish()
  }
}

/// Complete syntax tree: node arena + children index vector
pub struct OreqlSyntaxTree {
  pub(super) nodes: RawSyntaxNodeMultiArena,
  pub(super) children: Vec<u32>,
  pub(super) root: RawSyntaxNode,
}

impl OreqlSyntaxTree {
  #[inline]
  pub fn root(&self) -> OreqlSyntaxNode<'_> {
    OreqlSyntaxNode {
      id: OreqlSyntaxNodeId(self.root),
      tree: self,
    }
  }

  #[inline]
  pub fn node(&self, id: OreqlSyntaxNodeId) -> OreqlSyntaxNode<'_> {
    OreqlSyntaxNode { id, tree: self }
  }
}

impl<'a> OreqlSyntaxNode<'a> {
  /// Syntax kind
  #[inline]
  pub fn kind(self, _tree: &OreqlSyntaxTree) -> OreqlSyntaxKind {
    self.id.0.kind(&self.tree.nodes)
  }

  /// Whether this is a token (leaf)
  #[inline]
  pub fn is_token(self, _tree: &OreqlSyntaxTree) -> bool {
    self.kind(self.tree).is_token_group()
  }

  /// Whether this is an internal node
  #[inline]
  pub fn is_node(self, _tree: &OreqlSyntaxTree) -> bool {
    self.kind(self.tree).is_node_group()
  }

  #[inline]
  pub fn text_range(self, tree: &OreqlSyntaxTree) -> TextRange {
    if self.is_token(tree) {
      return unsafe { self.id.0.data(&self.tree.nodes).text_range };
    }

    let span = unsafe { self.id.0.data(&self.tree.nodes).children_span };
    if span.length == 0 {
      return TextRange::default();
    }

    // Walk to leftmost leaf
    let mut first = self.tree.node(OreqlSyntaxNodeId::from_index(
      self.tree.children[span.start as usize],
    ));
    while first.is_node(tree) {
      let child_span = unsafe { first.id.0.data(&self.tree.nodes).children_span };
      if child_span.length == 0 {
        return TextRange::default();
      }
      first = self.tree.node(OreqlSyntaxNodeId::from_index(
        self.tree.children[child_span.start as usize],
      ));
    }

    // Walk to rightmost leaf
    let mut last = self.tree.node(OreqlSyntaxNodeId::from_index(
      self.tree.children[(span.start + span.length - 1) as usize],
    ));

    while last.is_node(tree) {
      let child_span = unsafe { last.id.0.data(&self.tree.nodes).children_span };
      if child_span.length == 0 {
        return TextRange::default();
      }

      last = self.tree.node(OreqlSyntaxNodeId::from_index(
        self.tree.children[(child_span.start + child_span.length - 1) as usize],
      ));
    }

    TextRange {
      start_byte_offset: unsafe {
        first
          .id
          .0
          .data(&self.tree.nodes)
          .text_range
          .start_byte_offset
      },
      end_byte_offset: unsafe { last.id.0.data(&self.tree.nodes).text_range.end_byte_offset },
    }
  }

  /// Whether this is the root
  #[inline]
  pub fn is_root(self, _tree: &OreqlSyntaxTree) -> bool {
    self.id.0.parent(&self.tree.nodes) == NO_PARENT
  }

  /// Parent node
  #[inline]
  pub fn parent_node(self, _tree: &OreqlSyntaxTree) -> Option<OreqlSyntaxNode<'a>> {
    let parent_index = self.id.0.parent(&self.tree.nodes);
    if parent_index == NO_PARENT {
      return None;
    }
    Some(self.tree.node(OreqlSyntaxNodeId::from_index(parent_index)))
  }

  /// Iterator over direct children
  #[inline]
  pub fn children(self, tree: &OreqlSyntaxTree) -> SyntaxNodeChildrenIterator<'a> {
    if self.is_token(tree) {
      return SyntaxNodeChildrenIterator {
        tree: self.tree,
        children: &[],
        position: 0,
      };
    }
    let span = unsafe { self.id.0.data(&self.tree.nodes).children_span };
    let start = span.start as usize;
    let end = start + span.length as usize;
    SyntaxNodeChildrenIterator {
      tree: self.tree,
      children: &self.tree.children[start..end],
      position: 0,
    }
  }

  /// Number of direct children
  #[inline]
  pub fn child_count(self, tree: &OreqlSyntaxTree) -> usize {
    if self.is_token(tree) {
      return 0;
    }
    unsafe { self.id.0.data(&self.tree.nodes).children_span.length as usize }
  }

  /// Get the nth direct child
  #[inline]
  pub fn nth_child(self, tree: &OreqlSyntaxTree, index: usize) -> Option<OreqlSyntaxNode<'a>> {
    if self.is_token(tree) {
      return None;
    }
    let span = unsafe { self.id.0.data(&self.tree.nodes).children_span };
    if index >= span.length as usize {
      return None;
    }
    let child_index = self.tree.children[span.start as usize + index];
    Some(self.tree.node(OreqlSyntaxNodeId::from_index(child_index)))
  }

  /// First child
  #[inline]
  pub fn first_child(self, tree: &OreqlSyntaxTree) -> Option<OreqlSyntaxNode<'a>> {
    self.nth_child(tree, 0)
  }

  /// Last child
  #[inline]
  pub fn last_child(self, tree: &OreqlSyntaxTree) -> Option<OreqlSyntaxNode<'a>> {
    let count = self.child_count(tree);
    if count == 0 {
      return None;
    }
    self.nth_child(tree, count - 1)
  }

  /// First direct child with the given syntax kind
  #[inline]
  pub fn first_child_of_kind(
    self,
    tree: &OreqlSyntaxTree,
    target: OreqlSyntaxKind,
  ) -> Option<OreqlSyntaxNode<'a>> {
    self.children(tree).find(|child| child.kind(tree) == target)
  }

  /// Nth direct child with the given syntax kind (0-indexed)
  pub fn nth_child_of_kind(
    self,
    tree: &OreqlSyntaxTree,
    target: OreqlSyntaxKind,
    index: usize,
  ) -> Option<OreqlSyntaxNode<'a>> {
    self
      .children(tree)
      .filter(|child| child.kind(tree) == target)
      .nth(index)
  }
}

pub(super) const NO_PARENT: u32 = u32::MAX;

/// Data payload for a syntax node
///
/// - Tokens: text range (byte offsets into source)
/// - Internal nodes: children span (range into children index vector)
#[derive(Clone, Copy)]
#[repr(C)]
pub union SyntaxNodeData {
  pub text_range: TextRange,
  pub children_span: ChildrenSpan,
}

/// Span into the children index vector
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(C)]
pub struct ChildrenSpan {
  pub start: u32,
  pub length: u32,
}

pub struct SyntaxNodeChildrenIterator<'a> {
  tree: &'a OreqlSyntaxTree,
  children: &'a [u32],
  position: usize,
}

impl<'a> Iterator for SyntaxNodeChildrenIterator<'a> {
  type Item = OreqlSyntaxNode<'a>;

  #[inline]
  fn next(&mut self) -> Option<OreqlSyntaxNode<'a>> {
    if self.position >= self.children.len() {
      return None;
    }
    let index = self.children[self.position];
    self.position += 1;
    Some(self.tree.node(OreqlSyntaxNodeId::from_index(index)))
  }

  #[inline]
  fn size_hint(&self) -> (usize, Option<usize>) {
    let remaining = self.children.len() - self.position;
    (remaining, Some(remaining))
  }
}

impl ExactSizeIterator for SyntaxNodeChildrenIterator<'_> {}

oreql_macros::define_multi_arena! {
  /// Syntax node: kind + data + parent
  pub(super) struct RawSyntaxNode {
    kind: OreqlSyntaxKind,
    data: SyntaxNodeData,
    parent: u32,
  }
}

#[cfg(test)]
mod tests {
  use super::super::SyntaxTreeBuilder;
  use super::*;

  /// Flat tree: root with 3 token children
  #[test]
  fn flat_children() {
    let mut builder = SyntaxTreeBuilder::new();
    builder.start_node(OreqlSyntaxKind::Program);
    builder.push_token(
      OreqlSyntaxKind::KeywordSelect,
      TextRange {
        start_byte_offset: 0,
        end_byte_offset: 6,
      },
    );
    builder.push_token(
      OreqlSyntaxKind::Whitespace,
      TextRange {
        start_byte_offset: 6,
        end_byte_offset: 7,
      },
    );
    builder.push_token(
      OreqlSyntaxKind::Number,
      TextRange {
        start_byte_offset: 7,
        end_byte_offset: 8,
      },
    );
    builder.finish_node(OreqlSyntaxKind::Program);
    let tree = builder.finish();

    let root = tree.root();
    assert_eq!(root.kind(&tree), OreqlSyntaxKind::Program);
    assert!(root.is_root(&tree));
    assert_eq!(root.child_count(&tree), 3);

    let first = root.first_child(&tree).unwrap();
    assert_eq!(first.kind(&tree), OreqlSyntaxKind::KeywordSelect);
    assert_eq!(
      first.parent_node(&tree).unwrap().id.index(),
      root.id.index()
    );

    let last = root.last_child(&tree).unwrap();
    assert_eq!(last.kind(&tree), OreqlSyntaxKind::Number);
  }

  /// Nested tree: root -> statement -> token
  #[test]
  fn nested_children() {
    let mut builder = SyntaxTreeBuilder::new();
    builder.start_node(OreqlSyntaxKind::Program);
    builder.start_node(OreqlSyntaxKind::SelectStatement);
    builder.push_token(
      OreqlSyntaxKind::KeywordSelect,
      TextRange {
        start_byte_offset: 0,
        end_byte_offset: 6,
      },
    );
    builder.finish_node(OreqlSyntaxKind::SelectStatement);
    builder.finish_node(OreqlSyntaxKind::Program);
    let tree = builder.finish();

    let root = tree.root();
    assert_eq!(root.child_count(&tree), 1);

    let statement = root.first_child(&tree).unwrap();
    assert_eq!(statement.kind(&tree), OreqlSyntaxKind::SelectStatement);
    assert_eq!(statement.child_count(&tree), 1);

    let keyword = statement.first_child(&tree).unwrap();
    assert_eq!(keyword.kind(&tree), OreqlSyntaxKind::KeywordSelect);
    assert_eq!(
      keyword.parent_node(&tree).unwrap().id.index(),
      statement.id.index()
    );
    assert_eq!(
      statement.parent_node(&tree).unwrap().id.index(),
      root.id.index()
    );
  }

  /// Text span of internal node spans its children
  #[test]
  fn internal_node_text_span() {
    let mut builder = SyntaxTreeBuilder::new();
    builder.start_node(OreqlSyntaxKind::Program);
    builder.push_token(
      OreqlSyntaxKind::Number,
      TextRange {
        start_byte_offset: 0,
        end_byte_offset: 2,
      },
    );
    builder.push_token(
      OreqlSyntaxKind::Number,
      TextRange {
        start_byte_offset: 3,
        end_byte_offset: 5,
      },
    );
    builder.finish_node(OreqlSyntaxKind::Program);
    let tree = builder.finish();

    let span = tree.root().text_range(&tree);
    assert_eq!(span.start_byte_offset, 0);
    assert_eq!(span.end_byte_offset, 5);
  }

  /// first_child_of_kind finds correct child
  #[test]
  fn find_child_of_kind() {
    let mut builder = SyntaxTreeBuilder::new();
    builder.start_node(OreqlSyntaxKind::Program);
    builder.push_token(
      OreqlSyntaxKind::Whitespace,
      TextRange {
        start_byte_offset: 0,
        end_byte_offset: 1,
      },
    );
    builder.push_token(
      OreqlSyntaxKind::Number,
      TextRange {
        start_byte_offset: 1,
        end_byte_offset: 2,
      },
    );
    builder.finish_node(OreqlSyntaxKind::Program);
    let tree = builder.finish();

    let found = tree
      .root()
      .first_child_of_kind(&tree, OreqlSyntaxKind::Number);
    assert!(found.is_some());
    assert_eq!(found.unwrap().kind(&tree), OreqlSyntaxKind::Number);

    let not_found = tree
      .root()
      .first_child_of_kind(&tree, OreqlSyntaxKind::String);
    assert!(not_found.is_none());
  }
}
