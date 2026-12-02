use crate::OreqlSyntaxKind;
use crate::dialects::parse::{DialectParser, ParserContext};
use oreql_utils::TrieMap;

#[derive(Debug, Clone, Copy)]
pub struct SyntaxDispatchEntry {
  pub rank: u8,
  pub parse_fn: Option<fn(&mut ParserContext<'_>)>,
}

/// Trie-backed dispatch table
#[derive(Clone)]
pub struct SyntaxDispatchTable {
  trie: TrieMap<OreqlSyntaxKind, SyntaxDispatchEntry>,
}

impl SyntaxDispatchTable {
  pub fn from_entries(entries: &[(&[OreqlSyntaxKind], SyntaxDispatchEntry)]) -> Self {
    Self {
      trie: TrieMap::from_entries(entries),
    }
  }

  /// Match the longest `SyntaxDispatchEntry` prefix against significant tokens at the current position
  #[inline]
  pub fn match_prefix<D: DialectParser>(
    &self,
    context: &mut ParserContext<'_>,
  ) -> Option<(SyntaxDispatchEntry, usize)> {
    context.walk_trie_prefix_from::<D, _>(&self.trie, 0)
  }
}

impl From<&[(&[OreqlSyntaxKind], SyntaxDispatchEntry)]> for SyntaxDispatchTable {
  fn from(entries: &[(&[OreqlSyntaxKind], SyntaxDispatchEntry)]) -> Self {
    Self::from_entries(entries)
  }
}
