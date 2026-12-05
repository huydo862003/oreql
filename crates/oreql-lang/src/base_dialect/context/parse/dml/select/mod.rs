mod clauses;
mod handlers;
#[cfg(test)]
mod tests;

pub use clauses::{FromTablesConfig, WithClauseConfig};

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::{SyntaxDispatchTable, SyntaxKindSet};
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

#[derive(Clone, Copy)]
pub struct SelectConfig<'a> {
  pub post_select_clauses: &'a SyntaxDispatchTable,
  pub post_from_clauses: &'a SyntaxDispatchTable,
}

impl SelectConfig<'static> {
  /// Construct a `SelectConfig` from a dialect's parser config
  #[inline]
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      post_select_clauses: &config.select_post_select_clauses,
      post_from_clauses: &config.select_post_from_clauses,
    }
  }
}

#[derive(Clone, Copy)]
pub struct SelectItemConfig<'a> {
  pub table_alias_tokens: &'a SyntaxKindSet,
  pub star_modifiers: &'a SyntaxDispatchTable,
}

impl SelectItemConfig<'static> {
  /// Construct a `SelectItemConfig` from a dialect's parser config
  #[inline]
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      table_alias_tokens: &config.table_alias_tokens,
      star_modifiers: &config.select_star_modifiers,
    }
  }
}

impl ParserContext<'_> {
  /// [Backbone] Parse `SELECT [modifiers] exprs [INTO ...] [FROM ...] [clauses...]` or `FROM`-first `FROM ... [SELECT ...] [clauses...]`
  #[inline]
  pub fn parse_select<D: DialectParser>(&mut self, config: &SelectConfig) {
    let checkpoint = self.builder.checkpoint();
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWith) {
      D::parse_with_clause(self);
    }
    self.parse_select_body_at::<D>(checkpoint, config);
  }

  /// Parse the `SELECT ... [INTO ...] [FROM ...] [clauses...]` or `FROM`-first body starting at `checkpoint`
  #[inline]
  pub(super) fn parse_select_body_at<D: DialectParser>(
    &mut self,
    checkpoint: usize,
    config: &SelectConfig,
  ) {
    self.builder.start_node_at(checkpoint);
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFrom) {
      // DuckDB FROM-first query: `FROM table [SELECT ...] [clauses...] [SELECT ...] [clauses...]`
      D::parse_from_clause(self);
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSelect) {
        D::parse_select_clause(self);
        self.parse_unique_dispatch::<D>(config.post_select_clauses);
        self.parse_unique_dispatch::<D>(config.post_from_clauses);
      } else {
        self.parse_unique_dispatch::<D>(config.post_from_clauses);
        if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSelect) {
          D::parse_select_clause(self);
          self.parse_unique_dispatch::<D>(config.post_select_clauses);
          self.parse_unique_dispatch::<D>(config.post_from_clauses);
        }
      }
    } else if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSelect) {
      D::parse_select_clause(self);
      self.parse_unique_dispatch::<D>(config.post_select_clauses);
      D::parse_from_clause(self);
      self.parse_unique_dispatch::<D>(config.post_from_clauses);
    } else {
      let range = self.peek_next_significant_token::<D>().string;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedToken { expected: "SELECT" },
        range.start_byte_offset,
        range.end_byte_offset,
      );
    }
    self.synchronize_select_trailing_tokens::<D>();
    self.builder.finish_node(OreqlSyntaxKind::SelectStatement);
  }

  /// Wrap unexpected trailing tokens inside a `SELECT` statement, stopping at set-operation / subquery / newline-statement boundaries
  #[inline]
  fn synchronize_select_trailing_tokens<D: DialectParser>(&mut self) {
    let is_stop = |kind: OreqlSyntaxKind| {
      matches!(
        kind,
        OreqlSyntaxKind::Eof
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::RParen
          | OreqlSyntaxKind::KeywordUnion
          | OreqlSyntaxKind::KeywordIntersect
          | OreqlSyntaxKind::KeywordExcept
          | OreqlSyntaxKind::KeywordReturning
          | OreqlSyntaxKind::KeywordOn
      )
    };
    let next_kind = self.next_significant_kind::<D>();
    if is_stop(next_kind) {
      return;
    }
    // Leave a new statement starting on a new line for `parse_statement` to emit `ExpectedToken(";")`
    if self.has_newline_before_next_significant::<D>()
      && matches!(
        next_kind,
        OreqlSyntaxKind::KeywordSelect
          | OreqlSyntaxKind::KeywordWith
          | OreqlSyntaxKind::KeywordInsert
          | OreqlSyntaxKind::KeywordUpdate
          | OreqlSyntaxKind::KeywordDelete
          | OreqlSyntaxKind::KeywordMerge
          | OreqlSyntaxKind::KeywordCreate
          | OreqlSyntaxKind::KeywordAlter
          | OreqlSyntaxKind::KeywordDrop
          | OreqlSyntaxKind::KeywordTruncate
          | OreqlSyntaxKind::KeywordGrant
          | OreqlSyntaxKind::KeywordRevoke
          | OreqlSyntaxKind::KeywordBegin
          | OreqlSyntaxKind::KeywordCommit
          | OreqlSyntaxKind::KeywordRollback
          | OreqlSyntaxKind::KeywordExplain
      )
    {
      return;
    }
    self.synchronize_until::<D>(
      OreqlDiagnosticKind::UnexpectedToken,
      is_stop,
    );
  }

  /// [Backbone] Parse `SELECT [DISTINCT|ALL] [TOP n] expr [AS alias], ...`
  #[inline]
  pub fn parse_select_clause<D: DialectParser>(&mut self, clause_modifiers: &SyntaxDispatchTable) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSelect));
    self.eat_next_significant_token::<D>(); // SELECT
    // Optional modifiers (DISTINCT [ON (...)], ALL, TOP n [PERCENT] [WITH TIES])
    self.parse_unique_dispatch::<D>(clause_modifiers);
    // Comma-separated select items
    D::parse_select_item(self);
    while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      D::parse_select_item(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::SelectClause);
  }

  /// [Backbone] Parse a single select item: `expr [EXCEPT|EXCLUDE|REPLACE (...)] [AS alias]`
  #[inline]
  pub fn parse_select_item<D: DialectParser>(&mut self, config: &SelectItemConfig) {
    let item_checkpoint = self.builder.checkpoint();
    D::parse_expression(self);
    // Optional star-item modifiers (`* EXCEPT (...)`, `* EXCLUDE (...)`, `* REPLACE (...)`)
    while let Some((entry, _)) = config.star_modifiers.match_prefix::<D>(self) {
      // Do not mistake set-operation `EXCEPT [ALL|DISTINCT] SELECT/(SELECT ...)` for `* EXCEPT (cols)`
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordExcept) {
        let after_except = self.get_token_index_of_nth_significant::<D>(1);
        if self.peek_nth_token::<D>(after_except).kind != OreqlSyntaxKind::LParen {
          break;
        }
        let inside_paren = self.get_token_index_of_nth_significant::<D>(2);
        if matches!(
          self.peek_nth_token::<D>(inside_paren).kind,
          OreqlSyntaxKind::KeywordSelect | OreqlSyntaxKind::KeywordWith
        ) {
          break;
        }
      }
      if let Some(parse_fn) = entry.parse_fn {
        self.builder.start_node_at(item_checkpoint);
        parse_fn(self);
      } else {
        break;
      }
    }
    // Optional alias: `AS name` or bare identifier
    let has_explicit_as = self.eat_if::<D>(OreqlSyntaxKind::KeywordAs);
    if has_explicit_as
      || config
        .table_alias_tokens
        .contains(self.next_significant_kind::<D>())
    {
      self.builder.start_node_at(item_checkpoint);
      D::parse_identifier(self);
      self.builder.finish_node(OreqlSyntaxKind::AliasExpression);
    }
  }
}
