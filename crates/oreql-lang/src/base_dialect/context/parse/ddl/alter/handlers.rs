//! Dispatch-table leaf handlers for `ALTER TABLE` actions

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Dispatch handler] `ADD [COLUMN] [IF NOT EXISTS] name type [constraints]`
  #[inline]
  pub(crate) fn parse_alter_table_add_column<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAdd));
    self.eat_next_significant_token::<D>(); // ADD
    self.eat_if::<D>(OreqlSyntaxKind::KeywordColumn); // optional COLUMN
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordIf) {
      self.parse_if_not_exists_clause::<D>();
    }
    D::parse_non_cta_column_definition(self);
    // Recover unexpected tokens to next ALTER action keyword or statement end
    self.synchronize_alter_to_next_action::<D>();
  }

  /// [Dispatch handler] `ADD CONSTRAINT name <constraint_body>`
  #[inline]
  pub(crate) fn parse_alter_table_add_constraint<D: DialectParser>(
    &mut self,
    table_constraints: &SyntaxDispatchTable,
  ) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAdd));
    self.eat_next_significant_token::<D>(); // ADD
    loop {
      debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordConstraint));
      self.eat_next_significant_token::<D>(); // CONSTRAINT
      D::parse_identifier(self);
      // Dispatch constraint body using the same table_constraints table as CREATE TABLE
      if let Some((entry, matched_count)) = table_constraints.match_prefix::<D>(self) {
        if let Some(parse_fn) = entry.parse_fn {
          parse_fn(self);
        } else {
          for _ in 0..matched_count {
            self.eat_next_significant_token::<D>();
          }
        }
      } else {
        let peek = self.peek_next_significant_token::<D>();
        let start = peek.string.start_byte_offset;
        let end = peek.string.end_byte_offset;
        self.emit_error(
          OreqlDiagnosticKind::ExpectedOneOf {
            expected: "PRIMARY KEY, UNIQUE, FOREIGN KEY, CHECK, or EXCLUDE",
          },
          start,
          end,
        );
        self.consume_alter_action_error::<D>();
        break;
      }
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::Comma)
        && self.peek_nth_significant_token::<D>(1).kind == OreqlSyntaxKind::KeywordConstraint
      {
        self.eat_next_significant_token::<D>(); // ,
      } else {
        break;
      }
    }
  }

  /// [Dispatch handler] `DROP [COLUMN] [IF EXISTS] name [CASCADE|RESTRICT]`
  #[inline]
  pub(crate) fn parse_alter_table_drop_column<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDrop));
    self.eat_next_significant_token::<D>(); // DROP
    self.eat_if::<D>(OreqlSyntaxKind::KeywordColumn); // optional COLUMN
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordIf) {
      self.parse_if_exists_clause::<D>();
    }
    D::parse_identifier(self);
    // Optional CASCADE or RESTRICT
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordCascade | OreqlSyntaxKind::KeywordRestrict
    ) {
      self.parse_drop_behavior_clause::<D>();
    }
  }

  /// [Dispatch handler] `DROP CONSTRAINT [IF EXISTS] name [CASCADE|RESTRICT]`
  #[inline]
  pub(crate) fn parse_alter_table_drop_constraint<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDrop));
    self.eat_next_significant_token::<D>(); // DROP
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordConstraint));
    self.eat_next_significant_token::<D>(); // CONSTRAINT
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordIf) {
      self.parse_if_exists_clause::<D>();
    }
    D::parse_identifier(self);
    // Optional CASCADE or RESTRICT
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordCascade | OreqlSyntaxKind::KeywordRestrict
    ) {
      self.parse_drop_behavior_clause::<D>();
    }
  }

  /// [Dispatch handler] `ALTER [COLUMN] name <action>`
  #[inline]
  pub(crate) fn parse_alter_table_alter_column<D: DialectParser>(&mut self) {
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordAlter | OreqlSyntaxKind::Identifier
    ));
    self.eat_next_significant_token::<D>(); // ALTER or MODIFY
    self.eat_if::<D>(OreqlSyntaxKind::KeywordColumn); // optional COLUMN
    self.builder.start_node();
    D::parse_identifier(self);
    self.builder.finish_node(OreqlSyntaxKind::ColumnReference);
    // Dispatch column action via backbone hook
    D::parse_alter_column_action(self);
  }

  /// [Backbone] Parse ALTER COLUMN actions using dispatch table
  #[inline]
  pub fn parse_alter_column_action<D: DialectParser>(&mut self, actions: &SyntaxDispatchTable) {
    if let Some((entry, matched_count)) = actions.match_prefix::<D>(self) {
      if let Some(parse_fn) = entry.parse_fn {
        parse_fn(self);
      } else {
        for _ in 0..matched_count {
          self.eat_next_significant_token::<D>();
        }
      }
    } else {
      let peek = self.peek_next_significant_token::<D>();
      let start = peek.string.start_byte_offset;
      let end = peek.string.end_byte_offset;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedOneOf {
          expected: "TYPE, SET DEFAULT, DROP DEFAULT, SET NOT NULL, or DROP NOT NULL",
        },
        start,
        end,
      );
      self.consume_alter_action_error::<D>();
    }
  }

  /// Parse bare `ALTER COLUMN col data_type [COLLATE ...] [NULL | NOT NULL]` (T-SQL)
  #[inline]
  pub fn parse_alter_column_bare_type<D: DialectParser>(&mut self) {
    D::parse_data_type(self);
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordCollate) {
      D::parse_identifier(self);
    }
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordNot) {
      self.expect::<D>(
        OreqlSyntaxKind::KeywordNull,
        OreqlDiagnosticKind::ExpectedToken { expected: "NULL" },
      );
    } else {
      self.eat_if::<D>(OreqlSyntaxKind::KeywordNull);
    }
  }

  /// [Dispatch handler] `SET DEFAULT expr`
  #[inline]
  pub(crate) fn parse_alter_column_set_default<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSet));
    self.eat_next_significant_token::<D>(); // SET
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDefault));
    self.eat_next_significant_token::<D>(); // DEFAULT
    D::parse_expression(self);
  }

  /// [Dispatch handler] `[SET DATA] TYPE type [USING expr]`
  #[inline]
  pub(crate) fn parse_alter_column_type<D: DialectParser>(&mut self) {
    // Eat SET DATA TYPE or just TYPE
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordSet) {
      self.expect::<D>(
        OreqlSyntaxKind::KeywordData,
        OreqlDiagnosticKind::ExpectedToken { expected: "DATA" },
      );
      self.expect::<D>(
        OreqlSyntaxKind::KeywordType,
        OreqlDiagnosticKind::ExpectedToken { expected: "TYPE" },
      );
    } else {
      debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordType));
      self.eat_next_significant_token::<D>(); // TYPE
    }
    D::parse_data_type(self);
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordUsing) {
      D::parse_expression(self);
    }
  }

  /// [Dispatch handler] `RENAME [TO|AS] name`
  #[inline]
  pub(crate) fn parse_alter_table_rename<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordRename));
    self.eat_next_significant_token::<D>(); // RENAME
    // Optional TO or AS (high-consensus keywords, eaten directly)
    if !self.eat_if::<D>(OreqlSyntaxKind::KeywordTo) {
      self.eat_if::<D>(OreqlSyntaxKind::KeywordAs);
    }
    D::parse_table_reference(self);
  }

  /// [Dispatch handler] `RENAME COLUMN old TO new`
  #[inline]
  pub(crate) fn parse_alter_table_rename_column<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordRename));
    self.eat_next_significant_token::<D>(); // RENAME
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordColumn));
    self.eat_next_significant_token::<D>(); // COLUMN
    D::parse_identifier(self);
    self.expect::<D>(
      OreqlSyntaxKind::KeywordTo,
      OreqlDiagnosticKind::ExpectedToken { expected: "TO" },
    );
    D::parse_identifier(self);
  }

  /// [Dispatch handler] `SET (property = value, ...)` or `SET SCHEMA name` / `SET TABLESPACE name` etc
  #[inline]
  pub(crate) fn parse_alter_table_set<D: DialectParser>(
    &mut self,
    set_options: &SyntaxDispatchTable,
  ) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSet));
    self.eat_next_significant_token::<D>(); // SET
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.eat_next_significant_token::<D>(); // (
      loop {
        if self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen)
          || self.is_at_significant_kind::<D>(OreqlSyntaxKind::Eof)
        {
          break;
        }
        // key = value
        D::parse_identifier(self);
        self.expect::<D>(
          OreqlSyntaxKind::Eq,
          OreqlDiagnosticKind::ExpectedToken { expected: "=" },
        );
        D::parse_expression(self);
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
      self.expect::<D>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
    } else {
      // Non-parenthesized SET forms via dispatch
      if let Some((entry, matched_count)) = set_options.match_prefix::<D>(self) {
        if let Some(parse_fn) = entry.parse_fn {
          parse_fn(self);
        } else {
          for _ in 0..matched_count {
            self.eat_next_significant_token::<D>();
          }
        }
      } else {
        // Unknown SET form, recover to next ALTER action
        self.synchronize_alter_to_next_action::<D>();
      }
    }
  }

  /// [Dispatch handler] `SET SCHEMA name` / `SET TABLESPACE name`
  #[inline]
  pub(crate) fn parse_alter_table_set_ident<D: DialectParser>(&mut self) {
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordSchema | OreqlSyntaxKind::KeywordTablespace
    ));
    self.eat_next_significant_token::<D>(); // SCHEMA / TABLESPACE
    D::parse_identifier(self);
  }

  /// Consume bad tokens within an `ALTER TABLE` action until `,` or the next action keyword without emitting a duplicate diagnostic
  #[inline]
  fn consume_alter_action_error<D: DialectParser>(&mut self) {
    self.consume_error_tokens_until::<D>(|kind| {
      matches!(
        kind,
        OreqlSyntaxKind::Comma
          | OreqlSyntaxKind::KeywordAdd
          | OreqlSyntaxKind::KeywordDrop
          | OreqlSyntaxKind::KeywordAlter
          | OreqlSyntaxKind::KeywordRename
          | OreqlSyntaxKind::KeywordSet
      )
    });
  }

  /// Synchronize past unexpected tokens to the next ALTER TABLE action separator/keyword or statement end
  #[inline]
  fn synchronize_alter_to_next_action<D: DialectParser>(&mut self) {
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::Comma
        | OreqlSyntaxKind::KeywordAdd
        | OreqlSyntaxKind::KeywordDrop
        | OreqlSyntaxKind::KeywordAlter
        | OreqlSyntaxKind::KeywordRename
        | OreqlSyntaxKind::KeywordSet
        | OreqlSyntaxKind::Semicolon
        | OreqlSyntaxKind::CustomStatementDelimiter
        | OreqlSyntaxKind::Eof
    ) {
      return;
    }
    self.synchronize_until::<D>(
      OreqlDiagnosticKind::UnexpectedToken,
      |kind| {
        matches!(
          kind,
          OreqlSyntaxKind::Comma
            | OreqlSyntaxKind::KeywordAdd
            | OreqlSyntaxKind::KeywordDrop
            | OreqlSyntaxKind::KeywordAlter
            | OreqlSyntaxKind::KeywordRename
            | OreqlSyntaxKind::KeywordSet
        )
      },
    );
  }
}
