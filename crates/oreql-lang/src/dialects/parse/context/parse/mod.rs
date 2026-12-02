mod clauses;
mod dcl;
mod ddl;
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

  /// Wrap any remaining tokens before statement end in an ErrorNode
  #[inline]
  pub(crate) fn synchronize_trailing_tokens<D: DialectParser>(&mut self) {
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::Eof
        | OreqlSyntaxKind::Semicolon
        | OreqlSyntaxKind::CustomStatementDelimiter
        | OreqlSyntaxKind::RParen
        | OreqlSyntaxKind::KeywordUnion
        | OreqlSyntaxKind::KeywordIntersect
        | OreqlSyntaxKind::KeywordExcept
        | OreqlSyntaxKind::KeywordReturning
        | OreqlSyntaxKind::KeywordOn
    ) {
      return;
    }
    let start = self
      .peek_next_significant_token::<D>()
      .string
      .start_byte_offset;
    let mut end = start;
    self.builder.start_node();
    while !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::Eof
        | OreqlSyntaxKind::Semicolon
        | OreqlSyntaxKind::CustomStatementDelimiter
        | OreqlSyntaxKind::RParen
        | OreqlSyntaxKind::KeywordUnion
        | OreqlSyntaxKind::KeywordIntersect
        | OreqlSyntaxKind::KeywordExcept
        | OreqlSyntaxKind::KeywordReturning
        | OreqlSyntaxKind::KeywordOn
    ) {
      end = self
        .peek_next_significant_token::<D>()
        .string
        .end_byte_offset;
      self.eat_next_significant_token::<D>();
    }
    self.builder.finish_node(OreqlSyntaxKind::ErrorNode);
    self.emit_error(OreqlDiagnosticKind::UnexpectedToken, start, end);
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

  /// Parse a parenthesized comma-separated expression list: `(expr, expr, ...)`
  #[inline]
  pub fn parse_parenthesized_expression_list<D: DialectParser>(&mut self) {
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen) {
      self.parse_comma_separated_expressions::<D>();
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  }

  /// Parse a parenthesized comma-separated identifier list: `(name, name, ...)`
  #[inline]
  pub fn parse_parenthesized_identifier_list<D: DialectParser>(&mut self) {
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen) {
      self.parse_comma_separated_identifiers::<D>();
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  }
}
