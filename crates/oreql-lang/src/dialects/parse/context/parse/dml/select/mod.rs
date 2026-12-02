mod handlers;
#[cfg(test)]
mod tests;

use crate::OreqlSyntaxKind;
use crate::dialects::parse::DialectParser;
use crate::dialects::parse::configs::SelectItemConfig;
use crate::dialects::parse::context::ParserContext;
use crate::types::SyntaxDispatchTable;

impl ParserContext<'_> {
  /// [Backbone] Parse `SELECT [modifiers] exprs [FROM ...] [clauses...]` or `FROM`-first `FROM ... [SELECT ...] [clauses...]`
  #[inline]
  pub fn parse_select<D: DialectParser>(&mut self, post_from_clauses: &SyntaxDispatchTable) {
    let checkpoint = self.builder.checkpoint();
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWith) {
      D::parse_with_clause(self);
    }
    self.parse_select_body_at::<D>(checkpoint, post_from_clauses);
  }

  /// Parse the `SELECT ... [FROM ...] [clauses...]` or `FROM`-first body starting at `checkpoint`
  #[inline]
  pub(super) fn parse_select_body_at<D: DialectParser>(
    &mut self,
    checkpoint: usize,
    post_from_clauses: &SyntaxDispatchTable,
  ) {
    self.builder.start_node_at(checkpoint);
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFrom) {
      // DuckDB FROM-first query: `FROM table [SELECT ...] [clauses...] [SELECT ...] [clauses...]`
      D::parse_from_clause(self);
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSelect) {
        D::parse_select_clause(self);
        self.parse_unique_dispatch::<D>(post_from_clauses);
      } else {
        self.parse_unique_dispatch::<D>(post_from_clauses);
        if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSelect) {
          D::parse_select_clause(self);
          self.parse_unique_dispatch::<D>(post_from_clauses);
        }
      }
    } else {
      D::parse_select_clause(self);
      D::parse_from_clause(self);
      self.parse_unique_dispatch::<D>(post_from_clauses);
    }
    self.synchronize_trailing_tokens::<D>();
    self.builder.finish_node(OreqlSyntaxKind::SelectStatement);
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
