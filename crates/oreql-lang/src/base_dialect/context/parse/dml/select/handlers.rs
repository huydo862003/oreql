//! Dispatch-table handlers for `SELECT` clause modifiers (`DISTINCT [ON]`, `ALL`, `TOP`) and star-item modifiers (`EXCEPT`, `EXCLUDE`, `REPLACE`)

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Dispatch handler] Parse `DISTINCT [ON (expr, ...)]` (wired via `select_clause_modifiers`)
  pub fn parse_select_distinct_modifier<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDistinct));
    self.eat_next_significant_token::<D>(); // DISTINCT
    // PostgreSQL / DuckDB `DISTINCT ON (expr, ...)`
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordOn) {
      self.parse_parenthesized_expression_list::<D>();
    }
    self.builder.finish_node(OreqlSyntaxKind::SetQuantifier);
  }

  /// [Dispatch handler] Parse `ALL` set quantifier (wired via `select_clause_modifiers`)
  pub fn parse_select_all_modifier<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAll));
    self.eat_next_significant_token::<D>(); // ALL
    self.builder.finish_node(OreqlSyntaxKind::SetQuantifier);
  }

  /// [Dispatch handler] Parse `TOP expr [PERCENT] [WITH TIES]` (wired via `select_clause_modifiers`)
  pub fn parse_select_top_modifier<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordTop));
    self.eat_next_significant_token::<D>(); // TOP
    // Row count expression
    D::parse_expression(self);
    // Optional PERCENT modifier
    self.eat_if::<D>(OreqlSyntaxKind::KeywordPercent);
    // Optional WITH TIES modifier
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordWith) {
      self.expect::<D>(
        OreqlSyntaxKind::KeywordTies,
        OreqlDiagnosticKind::ExpectedToken { expected: "TIES" },
      );
    }
    self.builder.finish_node(OreqlSyntaxKind::TopClause);
  }

  /// [Dispatch handler] Parse `* EXCEPT (col1, ...)` or `* EXCLUDE (col1, ...)` (wired via `select_star_modifiers`)
  pub fn parse_select_except_modifier<D: DialectParser>(&mut self) {
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordExcept | OreqlSyntaxKind::KeywordExclude
    ));
    self.eat_next_significant_token::<D>(); // EXCEPT / EXCLUDE
    self.builder.start_node();
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.parse_parenthesized_column_reference_list::<D>();
    } else {
      // Snowflake single-column shorthand `EXCLUDE col`
      D::parse_identifier(self);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::SelectExceptColumnList);
    self
      .builder
      .finish_node(OreqlSyntaxKind::SelectExceptClause);
  }

  /// [Dispatch handler] Parse `* REPLACE (expr AS col, ...)` (wired via `select_star_modifiers`)
  pub fn parse_select_replace_modifier<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordReplace));
    self.eat_next_significant_token::<D>(); // REPLACE
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen) {
      D::parse_select_item(self);
      while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        D::parse_select_item(self);
      }
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::SelectReplaceClause);
  }

  /// [Dispatch handler] Parse `INTO [TEMPORARY|UNLOGGED] [TABLE] target` inside `SELECT` (wired via `select_post_select_clauses`)
  pub fn parse_select_into_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordInto));
    self.eat_next_significant_token::<D>(); // INTO
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordTemporary
        | OreqlSyntaxKind::KeywordTemp
        | OreqlSyntaxKind::KeywordUnlogged
    ) {
      self.eat_next_significant_token::<D>();
    }
    self.eat_if::<D>(OreqlSyntaxKind::KeywordTable);
    D::parse_table_expression(self);
    self.builder.finish_node(OreqlSyntaxKind::IntoClause);
  }
}

impl ParserContext<'_> {
  /// [Dispatch handler] Parse `* RENAME (col AS alias, ...)` (wired via `select_star_modifiers`)
  pub fn parse_select_rename_modifier<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordRename));
    self.eat_next_significant_token::<D>(); // RENAME
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen) {
      D::parse_select_item(self);
      while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        D::parse_select_item(self);
      }
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::SelectRenameClause);
  }
}
