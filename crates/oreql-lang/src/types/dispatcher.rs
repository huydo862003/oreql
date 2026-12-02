use crate::OreqlSyntaxKind;
use crate::dialects::parse::{DialectParser, ParserContext};
use oreql_utils::TrieMap;

#[derive(Debug, Clone, Copy)]
pub struct SyntaxDispatchEntry {
  pub rank: u8,
  pub parse_fn: Option<fn(&mut ParserContext<'_>)>,
}

impl SyntaxDispatchEntry {
  /// Keyword-only dispatch entry that consumes matched tokens without a custom handler
  pub const fn keyword(rank: u8) -> Self {
    Self {
      rank,
      parse_fn: None,
    }
  }

  /// Dispatch entry that delegates to `parse_fn`
  pub const fn handler(rank: u8, parse_fn: fn(&mut ParserContext<'_>)) -> Self {
    Self {
      rank,
      parse_fn: Some(parse_fn),
    }
  }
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
    self.match_prefix_from::<D>(context, 0)
  }

  /// Match the longest `SyntaxDispatchEntry` prefix against significant tokens starting at raw token `start_index`
  #[inline]
  pub fn match_prefix_from<D: DialectParser>(
    &self,
    context: &mut ParserContext<'_>,
    start_index: usize,
  ) -> Option<(SyntaxDispatchEntry, usize)> {
    context.walk_trie_prefix_from::<D, _>(&self.trie, start_index)
  }
}

impl From<&[(&[OreqlSyntaxKind], SyntaxDispatchEntry)]> for SyntaxDispatchTable {
  fn from(entries: &[(&[OreqlSyntaxKind], SyntaxDispatchEntry)]) -> Self {
    Self::from_entries(entries)
  }
}
