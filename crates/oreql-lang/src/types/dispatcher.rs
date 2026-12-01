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
      trie: TrieMap::from_entries(entries.iter().copied()),
    }
  }

  pub fn merge_conflict_groups(tables: &[&Self]) -> TrieMap<OreqlSyntaxKind, G> {
    let entries: Vec<(Vec<OreqlSyntaxKind>, G)> = tables
      .iter()
      .flat_map(|table| table.trie.entries())
      .filter_map(|(key, entry)| entry.conflict_group.map(|group| (key, group)))
      .collect();
    TrieMap::from_entries(entries.iter().map(|(key, group)| (key.as_slice(), *group)))
  }

  /// Match the longest `SyntaxDispatchEntry` prefix against significant tokens at the current position
  pub fn match_prefix<D: DialectParser>(
    &self,
    context: &mut ParserContext<'_>,
  ) -> Option<(SyntaxDispatchEntry<G>, usize)> {
    let mut node = 0usize;
    let mut token_index = 0usize;
    let mut significant_count = 0usize;
    let mut best: Option<(SyntaxDispatchEntry<G>, usize)> = None;

    loop {
      let kind = D::peek_nth_token(context, token_index).kind;
      token_index += 1;
      if kind.is_trivia_group() {
        continue;
      }
      if kind == OreqlSyntaxKind::Eof {
        break;
      }

      let Some(next) = self.trie.step(node, kind) else {
        break;
      };
      node = next;
      significant_count += 1;

      if let Some(entry) = self.trie.value_at(node) {
        best = Some((entry, significant_count));
      }
    }

    best
  }
}

impl<G: Copy + Into<u8>> From<&[(&[OreqlSyntaxKind], SyntaxDispatchEntry<G>)]>
  for SyntaxDispatchTable<G>
{
  fn from(entries: &[(&[OreqlSyntaxKind], SyntaxDispatchEntry<G>)]) -> Self {
    Self::from_entries(entries)
  }
}
