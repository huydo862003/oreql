use crate::OreqlSyntaxKind;
use crate::dialects::parse::{DialectParser, ParserContext};
use oreql_utils::TrieMap;

#[derive(Debug, Clone, Copy)]
pub struct SyntaxDispatchEntry<G: Copy + Into<u8>> {
  pub rank: u8,
  pub conflict_group: Option<G>,
  pub parse_fn: Option<fn(&mut ParserContext<'_>)>,
}

/// Trie-backed dispatch table
#[derive(Clone)]
pub struct SyntaxDispatchTable<G: Copy + Into<u8>> {
  trie: TrieMap<OreqlSyntaxKind, SyntaxDispatchEntry<G>>,
}

impl<G: Copy + Into<u8>> SyntaxDispatchTable<G> {
  pub fn from_entries(entries: &[(&[OreqlSyntaxKind], SyntaxDispatchEntry<G>)]) -> Self {
    Self {
      trie: TrieMap::from_entries(entries),
    }
  }

  /// Collect `(key, conflict_group)` entries from this table
  pub fn conflict_group_entries(&self) -> impl Iterator<Item = (Vec<OreqlSyntaxKind>, G)> + '_ {
    self
      .trie
      .entries()
      .into_iter()
      .filter_map(|(key, entry)| entry.conflict_group.map(|group| (key, group)))
  }

  pub fn merge_conflict_groups(tables: &[&Self]) -> TrieMap<OreqlSyntaxKind, G> {
    let entries: Vec<(Vec<OreqlSyntaxKind>, G)> = tables
      .iter()
      .flat_map(|table| table.conflict_group_entries())
      .collect();
    entries
      .iter()
      .map(|(key, group)| (key.as_slice(), *group))
      .collect()
  }

  /// Match the longest `SyntaxDispatchEntry` prefix against significant tokens at the current position
  #[inline]
  pub fn match_prefix<D: DialectParser>(
    &self,
    context: &mut ParserContext<'_>,
  ) -> Option<(SyntaxDispatchEntry<G>, usize)> {
    context.match_trie_prefix_at::<D, _>(&self.trie, 0)
  }
}

impl<G: Copy + Into<u8>> From<&[(&[OreqlSyntaxKind], SyntaxDispatchEntry<G>)]>
  for SyntaxDispatchTable<G>
{
  fn from(entries: &[(&[OreqlSyntaxKind], SyntaxDispatchEntry<G>)]) -> Self {
    Self::from_entries(entries)
  }
}
