use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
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

/// Trie-backed dispatch table generic over entry type
#[derive(Clone)]
pub struct DispatchTable<E: Copy> {
  trie: TrieMap<OreqlSyntaxKind, E>,
}

impl<E: Copy> DispatchTable<E> {
  pub fn from_entries(entries: &[(&[OreqlSyntaxKind], E)]) -> Self {
    Self {
      trie: TrieMap::from_entries(entries),
    }
  }

  /// Look up the entry for an exact key sequence
  #[inline]
  pub fn get(&self, keys: &[OreqlSyntaxKind]) -> Option<E> {
    self.trie.get(keys)
  }

  /// Return a new dispatch table containing all entries from `self` plus `extra`
  pub fn extend(&self, extra: &[(&[OreqlSyntaxKind], E)]) -> Self {
    Self {
      trie: self.trie.extend(extra),
    }
  }

  /// Match the longest prefix against significant tokens at the current position
  #[inline]
  pub fn match_prefix<D: DialectParser>(
    &self,
    context: &mut ParserContext<'_>,
  ) -> Option<(E, usize)> {
    self.match_prefix_from::<D>(context, 0)
  }

  /// Match the longest prefix against significant tokens starting at raw token `start_index`
  #[inline]
  pub fn match_prefix_from<D: DialectParser>(
    &self,
    context: &mut ParserContext<'_>,
    start_index: usize,
  ) -> Option<(E, usize)> {
    context.walk_trie_prefix_from::<D, _>(&self.trie, start_index)
  }
}

pub type SyntaxDispatchTable = DispatchTable<SyntaxDispatchEntry>;
