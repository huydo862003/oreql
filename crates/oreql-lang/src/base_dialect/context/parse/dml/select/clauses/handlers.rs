//! Dispatch-table handlers for shared SQL clauses and DML modifiers (`USING`, `FOR UPDATE`, `OR <conflict>`)

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::base_dialect::context::parse::expressions::IdentifierConfig;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Dispatch handler] Parse `USING table_expr [, table_expr ...]` (wired via `delete_post_from_clauses`)
  #[inline]
  pub fn parse_using_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordUsing));
    self.eat_next_significant_token::<D>(); // USING
    D::parse_from_tables(self);
    self.builder.finish_node(OreqlSyntaxKind::UsingClause);
  }


  /// [Dispatch handler] Parse `FOR UPDATE|SHARE [OF table [, table]] [NOWAIT|SKIP LOCKED|WAIT n]` (wired via `select_post_from_clauses`)
  #[inline]
  pub fn parse_for_update_clause<D: DialectParser>(&mut self, config: &IdentifierConfig) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFor));
    self.eat_next_significant_token::<D>(); // FOR
    // Lock strength: UPDATE, SHARE, NO KEY UPDATE, KEY SHARE
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordUpdate | OreqlSyntaxKind::KeywordShare
    ) {
      self.eat_next_significant_token::<D>();
    } else {
      while config
        .allowed_unquoted
        .contains(self.next_significant_kind::<D>())
      {
        self.eat_next_significant_token::<D>();
      }
    }
    // Optional target table list: OF t1, t2
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordOf) {
      self.parse_comma_separated_table_references::<D>();
    }
    // Optional wait behavior: NOWAIT, SKIP LOCKED, WAIT n
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordNowait) {
      self.eat_next_significant_token::<D>();
    } else {
      while config
        .allowed_unquoted
        .contains(self.next_significant_kind::<D>())
      {
        let kind = self.next_significant_kind::<D>();
        let is_wait = kind == OreqlSyntaxKind::KeywordWait;
        self.eat_next_significant_token::<D>();
        if is_wait {
          D::parse_expression(self);
          break;
        }
      }
    }
    self.builder.finish_node(OreqlSyntaxKind::ForUpdateClause);
  }


  /// [Dispatch handler] Parse SQL Server `OUTPUT expr [AS alias] [, ...] [INTO target [(cols)]]`
  #[inline]
  pub fn parse_output_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOutput));
    self.eat_next_significant_token::<D>(); // OUTPUT
    // Comma-separated output expressions
    D::parse_select_item(self);
    while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      D::parse_select_item(self);
    }
    // Optional `INTO target [(col1, col2)]`
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordInto) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // INTO
      D::parse_table_expression(self);
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
        self.parse_parenthesized_column_reference_list::<D>();
      }
      self.builder.finish_node(OreqlSyntaxKind::IntoClause);
    }
    self.builder.finish_node(OreqlSyntaxKind::OutputClause);
  }


  /// [Dispatch handler] Parse SQLite conflict-resolution modifier `OR REPLACE|IGNORE|ABORT|FAIL|ROLLBACK`
  #[inline]
  pub fn parse_dml_or_conflict_modifier<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOr));
    self.eat_next_significant_token::<D>(); // OR
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordReplace
        | OreqlSyntaxKind::KeywordIgnore
        | OreqlSyntaxKind::KeywordRollback
        | OreqlSyntaxKind::KeywordAbort
        | OreqlSyntaxKind::KeywordFail
    ) {
      self.eat_next_significant_token::<D>();
    } else {
      let text_ref = self.peek_next_significant_token::<D>().string;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedOneOf {
          expected: "REPLACE, IGNORE, ABORT, FAIL, or ROLLBACK",
        },
        text_ref.start_byte_offset,
        text_ref.end_byte_offset,
      );
    }
  }
}
