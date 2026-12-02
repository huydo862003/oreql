mod clauses;
mod dcl;
mod ddl;
pub use ddl::{
  ColumnConstraintsConfig, ColumnGeneratedConstraintConfig, CreateConfig, CreateTableConfig,
  CreateTablePostAliasConfig, CreateTablePostBodyConfig, CreateTablePostNameConfig,
  CreateTablePostSchemaConfig, CreateTablePostfixModifierConfig, CreateTablePrefixModifierConfig,
  CreateTableSchemaConfig, TableConstraintsConfig,
};
mod dml;
mod expressions;
mod statements;
mod transactions;

use oreql_utils::TrieMap;

use crate::dialects::parse::DialectParser;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

use super::ParserContext;

impl ParserContext<'_> {
  /// Match the longest prefix in `trie` over significant tokens starting at `start_index`, returning `(value, matched_significant_count)`
  #[inline]
  pub(crate) fn walk_trie_prefix_from<D: DialectParser, V: Copy>(
    &mut self,
    trie: &TrieMap<OreqlSyntaxKind, V>,
    start_index: usize,
  ) -> Option<(V, usize)> {
    let mut node = 0usize;
    let mut token_index = start_index;
    let mut significant_count = 0usize;
    let mut best: Option<(V, usize)> = None;

    loop {
      let kind = self.peek_nth_token::<D>(token_index).kind;
      token_index += 1;
      if kind.is_trivia_group() {
        continue;
      }
      if kind == OreqlSyntaxKind::Eof {
        break;
      }
      let Some(next) = trie.step(node, kind) else {
        break;
      };
      node = next;
      significant_count += 1;
      if let Some(value) = trie.value_at(node) {
        best = Some((value, significant_count));
      }
    }

    best
  }

  /// Consume unexpected tokens into an [`OreqlSyntaxKind::ErrorNode`] until `stop` returns `true`
  /// at delimiter depth 0 (or a statement boundary is reached), emitting `diagnostic`
  pub(crate) fn synchronize_until<D: DialectParser>(
    &mut self,
    diagnostic: OreqlDiagnosticKind,
    mut stop: impl FnMut(OreqlSyntaxKind) -> bool,
  ) {
    let first = self.peek_next_significant_token::<D>();
    let start = first.string.start_byte_offset;
    let mut end = first.string.end_byte_offset;

    if stop(first.kind)
      || matches!(
        first.kind,
        OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::Eof
      )
    {
      self.emit_error(diagnostic, start, end);
      return;
    }

    let mut paren_depth: usize = 0;
    let mut bracket_depth: usize = 0;
    let mut brace_depth: usize = 0;

    self.builder.start_node(OreqlSyntaxKind::ErrorNode);
    loop {
      let kind = self.next_significant_kind::<D>();
      if matches!(
        kind,
        OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::Eof
      ) {
        break;
      }
      if paren_depth == 0 && bracket_depth == 0 && brace_depth == 0 && stop(kind) {
        break;
      }
      match kind {
        OreqlSyntaxKind::LParen => paren_depth += 1,
        OreqlSyntaxKind::RParen => paren_depth = paren_depth.saturating_sub(1),
        OreqlSyntaxKind::LBracket => bracket_depth += 1,
        OreqlSyntaxKind::RBracket => bracket_depth = bracket_depth.saturating_sub(1),
        OreqlSyntaxKind::LBrace => brace_depth += 1,
        OreqlSyntaxKind::RBrace => brace_depth = brace_depth.saturating_sub(1),
        _ => {}
      }
      let (_, text) = self.eat_next_significant_token::<D>();
      end = text.end_byte_offset;
    }
    self.builder.finish_node(OreqlSyntaxKind::ErrorNode);
    self.emit_error(diagnostic, start, end);
  }

  /// Parse ranked dispatch table entries, pushing matched tokens into the current node or delegating to `entry.parse_fn` when present
  #[inline]
  pub fn parse_with_dispatch_table<D: DialectParser>(&mut self, table: &SyntaxDispatchTable) {
    let mut last_rank = 0u8;

    while let Some((entry, matched_count)) = table
      .match_prefix::<D>(self)
      .filter(|(entry, _)| entry.rank >= last_rank)
    {
      last_rank = entry.rank;
      if let Some(parse_fn) = entry.parse_fn {
        parse_fn(self);
      } else {
        for _ in 0..matched_count {
          self.eat_next_significant_token::<D>();
        }
      }
    }
  }
}
