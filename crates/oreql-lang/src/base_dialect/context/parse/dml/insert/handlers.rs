//! Dispatch-table handlers for `INSERT` body and post-body clauses (`(SELECT ...)`, `ON CONFLICT`, `ON DUPLICATE KEY UPDATE`)

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Dispatch handler] Parse PostgreSQL `OVERRIDING { SYSTEM | USER } VALUE` (wired via `insert_pre_body_clauses`)
  pub fn parse_insert_overriding_clause<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOverriding));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // OVERRIDING
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordSystem | OreqlSyntaxKind::KeywordUser
    ) {
      self.eat_next_significant_token::<D>();
    } else {
      let peek = self.peek_next_significant_token::<D>();
      let start = peek.string.start_byte_offset;
      let end = peek.string.end_byte_offset;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedOneOf {
          expected: "SYSTEM or USER",
        },
        start,
        end,
      );
    }
    self.expect::<D>(
      OreqlSyntaxKind::KeywordValue,
      OreqlDiagnosticKind::ExpectedToken { expected: "VALUE" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::OverridingValueClause);
  }

  /// [Dispatch handler] Parse a parenthesized query `(SELECT ...)` as an `INSERT` source (wired via `insert_body_clauses`)
  pub fn parse_insert_subquery<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // (
    D::parse_dml_query_statement(self);
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::SubqueryExpression);
  }

  /// [Dispatch handler] Parse `ON CONFLICT [(cols) [WHERE pred] | ON CONSTRAINT name] DO NOTHING | DO UPDATE SET ... [WHERE ...]`
  pub fn parse_on_conflict_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOn));
    self.eat_next_significant_token::<D>(); // ON
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordConflict));
    self.eat_next_significant_token::<D>(); // CONFLICT

    // Optional conflict target: `(col1, col2) [WHERE pred]` or `ON CONSTRAINT name`
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.parse_parenthesized_column_reference_list::<D>();
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWhere) {
        D::parse_where_clause(self);
      }
    } else if self.eat_if::<D>(OreqlSyntaxKind::KeywordOn) {
      self.expect::<D>(
        OreqlSyntaxKind::KeywordConstraint,
        OreqlDiagnosticKind::ExpectedToken {
          expected: "CONSTRAINT",
        },
      );
      self.builder.start_node();
      D::parse_identifier(self);
      self.builder.finish_node(OreqlSyntaxKind::ConstraintName);
    }

    // Conflict action: `DO NOTHING` or `DO UPDATE SET ... [WHERE ...]`
    if self.expect::<D>(
      OreqlSyntaxKind::KeywordDo,
      OreqlDiagnosticKind::ExpectedToken { expected: "DO" },
    ) {
      match self.next_significant_kind::<D>() {
        OreqlSyntaxKind::KeywordNothing => {
          self.eat_next_significant_token::<D>(); // NOTHING
        }
        OreqlSyntaxKind::KeywordUpdate => {
          self.eat_next_significant_token::<D>(); // UPDATE
          if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSet) {
            D::parse_set_clause(self);
          } else {
            let peek = self.peek_next_significant_token::<D>();
            let start = peek.string.start_byte_offset;
            let end = peek.string.end_byte_offset;
            self.emit_error(
              OreqlDiagnosticKind::ExpectedToken { expected: "SET" },
              start,
              end,
            );
          }
          if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWhere) {
            D::parse_where_clause(self);
          }
        }
        _ => {
          let peek = self.peek_next_significant_token::<D>();
          let start = peek.string.start_byte_offset;
          let end = peek.string.end_byte_offset;
          self.emit_error(
            OreqlDiagnosticKind::ExpectedOneOf {
              expected: "NOTHING or UPDATE",
            },
            start,
            end,
          );
        }
      }
    }

    self.builder.finish_node(OreqlSyntaxKind::OnConflictClause);
  }

  /// [Dispatch handler] Parse MySQL `ON DUPLICATE KEY UPDATE col = expr [, ...]`
  pub fn parse_on_duplicate_key_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOn));
    self.eat_next_significant_token::<D>(); // ON
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDuplicate));
    self.eat_next_significant_token::<D>(); // DUPLICATE
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordKey));
    self.eat_next_significant_token::<D>(); // KEY
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordUpdate));
    self.eat_next_significant_token::<D>(); // UPDATE
    self.parse_set_assignments_node::<D>();
    self
      .builder
      .finish_node(OreqlSyntaxKind::OnDuplicateKeyClause);
  }
}
