mod commands;
mod dcl;
mod ddl;
mod dml;
mod explain;
mod expressions;
mod statements;
mod transactions;
pub use commands::{
  AnalyzeConfig, CommentConfig, KillConfig, LoadConfig, PragmaConfig, SetConfig, ShowConfig,
  VacuumConfig,
};
pub use ddl::{
  ColumnConstraintConfig, ColumnConstraintValue, ColumnGeneratedConstraintConfig,
  CreateTableConfig, CreateTableSchemaConfig, KeyConstraintConfig, KeyConstraintFeatures,
  ObjectHandlerConfig, ObjectTargetKind, PropertyEqMode, PropertyValueKind, TablePropertyConfig,
};
pub use dml::{
  DeleteConfig, DmlQueryConfig, FromTablesConfig, InsertConfig, MergeConfig, SelectConfig,
  SelectItemConfig, UpdateConfig, WithClauseConfig, WithStatementConfig,
};
pub use expressions::{DataTypeConfig, ExpressionConfig, IdentifierConfig, TableExpressionConfig};
use oreql_utils::TrieMap;

use crate::base_dialect::DialectParser;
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
  #[inline]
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
          | OreqlSyntaxKind::CustomBatchDelimiter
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

    self.builder.start_node();
    loop {
      let kind = self.next_significant_kind::<D>();
      if matches!(
        kind,
        OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::CustomBatchDelimiter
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

  /// Parse ranked dispatch table entries allowing same-rank repeats (for properties/modifiers)
  #[inline]
  pub fn parse_repeatable_dispatch<D: DialectParser>(&mut self, table: &SyntaxDispatchTable) {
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

  /// Parse ranked dispatch table entries requiring strictly increasing ranks (for unique clauses)
  #[inline]
  pub fn parse_unique_dispatch<D: DialectParser>(&mut self, table: &SyntaxDispatchTable) {
    let mut last_rank = 0u8;

    while let Some((entry, matched_count)) = table
      .match_prefix::<D>(self)
      .filter(|(entry, _)| entry.rank > last_rank)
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

  /// Consume unexpected tokens into an [`OreqlSyntaxKind::ErrorNode`] until `stop` returns `true`
  /// at delimiter depth 0 (or a statement boundary is reached), without emitting an additional diagnostic
  ///
  /// Use this after emitting a specific diagnostic (such as `ExpectedOneOf`) to avoid duplicate errors
  #[inline]
  pub(crate) fn consume_error_tokens_until<D: DialectParser>(
    &mut self,
    mut stop: impl FnMut(OreqlSyntaxKind) -> bool,
  ) {
    let first_kind = self.next_significant_kind::<D>();
    if stop(first_kind)
      || matches!(
        first_kind,
        OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::CustomBatchDelimiter
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::Eof
      )
    {
      return;
    }

    let mut paren_depth: usize = 0;
    let mut bracket_depth: usize = 0;
    let mut brace_depth: usize = 0;

    self.builder.start_node();
    loop {
      let kind = self.next_significant_kind::<D>();
      if matches!(
        kind,
        OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::CustomBatchDelimiter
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
      self.eat_next_significant_token::<D>();
    }
    self.builder.finish_node(OreqlSyntaxKind::ErrorNode);
  }

  // Shared comma-separated list parsing helpers

  /// Parse a comma-separated list of expressions: `expr, expr, ...`
  #[inline]
  pub fn parse_comma_separated_expressions<D: DialectParser>(&mut self) {
    D::parse_expression(self);
    while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      D::parse_expression(self);
    }
  }

  /// Parse a comma-separated list of identifiers: `name, name, ...`
  #[inline]
  pub fn parse_comma_separated_identifiers<D: DialectParser>(&mut self) {
    D::parse_identifier(self);
    while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      D::parse_identifier(self);
    }
  }

  /// Parse a comma-separated list of table references: `table, table, ...`
  #[inline]
  pub fn parse_comma_separated_table_references<D: DialectParser>(&mut self) {
    D::parse_table_reference(self);
    while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      D::parse_table_reference(self);
    }
  }

  /// Parse a parenthesized comma-separated expression list: `(expr, expr, ...)` with item-level recovery
  #[inline]
  pub fn parse_parenthesized_expression_list<D: DialectParser>(&mut self) {
    if !self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    ) {
      return;
    }
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen) {
      loop {
        D::parse_expression(self);
        if !matches!(
          self.next_significant_kind::<D>(),
          OreqlSyntaxKind::Comma
            | OreqlSyntaxKind::RParen
            | OreqlSyntaxKind::Semicolon
            | OreqlSyntaxKind::CustomStatementDelimiter
            | OreqlSyntaxKind::CustomBatchDelimiter
            | OreqlSyntaxKind::Eof
        ) {
          self.synchronize_until::<D>(
            OreqlDiagnosticKind::UnexpectedToken,
            |kind| {
              matches!(
                kind,
                OreqlSyntaxKind::Comma | OreqlSyntaxKind::RParen
              )
            },
          );
        }
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  }

  /// Parse a parenthesized comma-separated identifier list: `(name, name, ...)` with item-level recovery
  #[inline]
  pub fn parse_parenthesized_identifier_list<D: DialectParser>(&mut self) {
    if !self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    ) {
      return;
    }
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen) {
      loop {
        D::parse_identifier(self);
        if !matches!(
          self.next_significant_kind::<D>(),
          OreqlSyntaxKind::Comma
            | OreqlSyntaxKind::RParen
            | OreqlSyntaxKind::Semicolon
            | OreqlSyntaxKind::CustomStatementDelimiter
            | OreqlSyntaxKind::CustomBatchDelimiter
            | OreqlSyntaxKind::Eof
        ) {
          self.synchronize_until::<D>(
            OreqlDiagnosticKind::UnexpectedToken,
            |kind| {
              matches!(
                kind,
                OreqlSyntaxKind::Comma | OreqlSyntaxKind::RParen
              )
            },
          );
        }
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  }
}
