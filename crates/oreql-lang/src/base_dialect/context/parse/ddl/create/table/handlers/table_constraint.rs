//! Dispatch-table handlers for table-level constraints and inline indexes inside `CREATE TABLE (...)`

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

pub struct KeyConstraintConfig<'a> {
  pub pre_columns: &'a SyntaxDispatchTable,
  pub post_columns: &'a SyntaxDispatchTable,
  pub constraint_modifiers: Option<&'a SyntaxDispatchTable>,
}

impl ParserContext<'_> {
  /// [Dispatch handler] Parse `CONSTRAINT <name> <table_constraint>` (wired via `table_constraints`)
  pub fn parse_table_named_constraint<D: DialectParser>(
    &mut self,
    table_constraints: &SyntaxDispatchTable,
  ) {
    self.dispatch_named_constraint::<D>(table_constraints);
  }

  /// [Dispatch handler] Parse table-level `PRIMARY KEY [pre] (<cols>) [post] [modifiers]` (wired via `table_constraints`)
  pub fn parse_table_primary_key_constraint<D: DialectParser>(
    &mut self,
    config: &KeyConstraintConfig,
  ) {
    self.builder.start_node();
    self.eat_optional_constraint_name::<D>();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordPrimaryKey));
    self.eat_next_significant_token::<D>(); // PRIMARY KEY
    self.parse_dispatch::<D>(config.pre_columns);
    self.parse_parenthesized_column_list::<D>();
    self.parse_dispatch::<D>(config.post_columns);
    if let Some(modifiers) = config.constraint_modifiers {
      self.parse_constraint_modifiers::<D>(modifiers);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::PrimaryKeyConstraint);
  }

  /// [Dispatch handler] Parse table-level `UNIQUE [pre] (<cols>) [post] [modifiers]` (wired via `table_constraints`)
  pub fn parse_table_unique_constraint<D: DialectParser>(&mut self, config: &KeyConstraintConfig) {
    self.builder.start_node();
    self.eat_optional_constraint_name::<D>();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordUnique));
    self.eat_next_significant_token::<D>(); // UNIQUE
    self.parse_dispatch::<D>(config.pre_columns);
    // Optional inline constraint/index name before `(`
    if !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::LParen | OreqlSyntaxKind::KeywordUsing | OreqlSyntaxKind::Eof
    ) && self
      .next_significant_kind::<D>()
      .is_can_be_identifier_group()
    {
      self.builder.start_node();
      D::parse_identifier(self);
      self.builder.finish_node(OreqlSyntaxKind::ConstraintName);
    }
    self.parse_parenthesized_column_list::<D>();
    self.parse_dispatch::<D>(config.post_columns);
    if let Some(modifiers) = config.constraint_modifiers {
      self.parse_constraint_modifiers::<D>(modifiers);
    }
    self.builder.finish_node(OreqlSyntaxKind::UniqueConstraint);
  }

  /// [Dispatch handler] Parse table-level `FOREIGN KEY [pre] (<cols>) REFERENCES ... [modifiers]` (wired via `table_constraints`)
  pub fn parse_table_foreign_key_constraint<D: DialectParser>(
    &mut self,
    config: &KeyConstraintConfig,
  ) {
    self.builder.start_node();
    self.eat_optional_constraint_name::<D>();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordForeignKey));
    self.eat_next_significant_token::<D>(); // FOREIGN KEY
    self.parse_dispatch::<D>(config.pre_columns);
    // Optional inline constraint name before `(` (MySQL)
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen)
      && self
        .next_significant_kind::<D>()
        .is_can_be_identifier_group()
    {
      self.builder.start_node();
      D::parse_identifier(self);
      self.builder.finish_node(OreqlSyntaxKind::ConstraintName);
    }
    self.parse_parenthesized_column_list::<D>();
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordReferences) {
      self.parse_references_constraint::<D>(config.constraint_modifiers);
    } else {
      // FK without REFERENCES: still parse ON DELETE/ON UPDATE actions
      self.parse_fk_actions::<D>();
    }
    if let Some(modifiers) = config.constraint_modifiers {
      self.parse_constraint_modifiers::<D>(modifiers);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::ForeignKeyConstraint);
  }

  /// [Dispatch handler] Parse table-level `CHECK (<expr>) [modifiers]` (wired via `table_constraints`)
  pub fn parse_table_check_constraint<D: DialectParser>(
    &mut self,
    constraint_modifiers: &SyntaxDispatchTable,
  ) {
    self.builder.start_node();
    self.eat_optional_constraint_name::<D>();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCheck));
    self.eat_next_significant_token::<D>(); // CHECK
    D::parse_expression(self);
    self.parse_constraint_modifiers::<D>(constraint_modifiers);
    self.builder.finish_node(OreqlSyntaxKind::CheckConstraint);
  }

  /// [Dispatch handler] Parse inline `[FULLTEXT | SPATIAL] INDEX | KEY [name] [pre] (<cols>) [post]` (wired via `table_constraints`)
  pub fn parse_table_index_definition<D: DialectParser>(&mut self, config: &KeyConstraintConfig) {
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordFulltext
        | OreqlSyntaxKind::KeywordSpatial
        | OreqlSyntaxKind::KeywordIndex
        | OreqlSyntaxKind::KeywordKey
    ));
    self.builder.start_node();
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordFulltext | OreqlSyntaxKind::KeywordSpatial
    ) {
      self.eat_next_significant_token::<D>();
    }
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordIndex | OreqlSyntaxKind::KeywordKey
    ) {
      self.eat_next_significant_token::<D>();
    }
    if !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::LParen | OreqlSyntaxKind::KeywordUsing
    ) {
      D::parse_identifier(self);
    }
    self.parse_dispatch::<D>(config.pre_columns);
    self.parse_parenthesized_column_list::<D>();
    self.parse_dispatch::<D>(config.post_columns);
    self.builder.finish_node(OreqlSyntaxKind::IndexDefinition);
  }

  /// [Dispatch handler] Parse table-level `EXCLUDE [USING <method>] (<expr>) [modifiers]` (wired via `table_constraints`)
  pub fn parse_table_exclude_constraint<D: DialectParser>(
    &mut self,
    constraint_modifiers: &SyntaxDispatchTable,
  ) {
    self.builder.start_node();
    self.eat_optional_constraint_name::<D>();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordExclude));
    self.eat_next_significant_token::<D>(); // EXCLUDE
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordUsing) {
      D::parse_identifier(self);
    }
    // Parse (elem WITH op [, elem WITH op]*) as a flat paren group
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // (
      let mut depth: usize = 1;
      while depth > 0 {
        let kind = self.next_significant_kind::<D>();
        match kind {
          OreqlSyntaxKind::LParen => {
            depth += 1;
            self.eat_next_significant_token::<D>();
          }
          OreqlSyntaxKind::RParen => {
            depth -= 1;
            self.eat_next_significant_token::<D>();
          }
          OreqlSyntaxKind::Eof
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::CustomStatementDelimiter => break,
          _ => {
            self.eat_next_significant_token::<D>();
          }
        }
      }
      self.builder.finish_node(OreqlSyntaxKind::ParenExpression);
    }
    self.parse_constraint_modifiers::<D>(constraint_modifiers);
    self.builder.finish_node(OreqlSyntaxKind::ExcludeConstraint);
  }

  /// Parse `REFERENCES table [(cols)] [MATCH ...] [ON DELETE|UPDATE action]... [modifiers]`
  pub fn parse_references_constraint<D: DialectParser>(
    &mut self,
    constraint_modifiers: Option<&SyntaxDispatchTable>,
  ) {
    self.builder.start_node();
    self.eat_optional_constraint_name::<D>();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordReferences));
    self.eat_next_significant_token::<D>(); // REFERENCES
    D::parse_name_reference(self);
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.parse_parenthesized_column_list::<D>();
    }
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordMatch)
      && matches!(
        self.peek_nth_significant_token::<D>(1).kind,
        OreqlSyntaxKind::KeywordFull
          | OreqlSyntaxKind::KeywordPartial
          | OreqlSyntaxKind::KeywordSimple
      )
    {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // MATCH
      self.eat_next_significant_token::<D>(); // FULL / PARTIAL / SIMPLE
      self.builder.finish_node(OreqlSyntaxKind::FkMatchClause);
    }
    self.parse_fk_actions::<D>();
    if let Some(modifiers) = constraint_modifiers {
      self.parse_constraint_modifiers::<D>(modifiers);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::ReferencesConstraint);
  }

  /// Parse `ON DELETE/UPDATE {CASCADE|RESTRICT|NO ACTION|SET NULL|SET DEFAULT}` actions
  pub fn parse_fk_actions<D: DialectParser>(&mut self) {
    while self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOn)
      && matches!(
        self.peek_nth_significant_token::<D>(1).kind,
        OreqlSyntaxKind::KeywordDelete | OreqlSyntaxKind::KeywordUpdate
      )
    {
      let action_node =
        if self.peek_nth_significant_token::<D>(1).kind == OreqlSyntaxKind::KeywordDelete {
          OreqlSyntaxKind::OnDeleteAction
        } else {
          OreqlSyntaxKind::OnUpdateAction
        };
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // ON
      self.eat_next_significant_token::<D>(); // DELETE / UPDATE
      match self.next_significant_kind::<D>() {
        OreqlSyntaxKind::KeywordCascade | OreqlSyntaxKind::KeywordRestrict => {
          self.eat_next_significant_token::<D>();
        }
        OreqlSyntaxKind::KeywordNo => {
          self.eat_next_significant_token::<D>(); // NO
          self.eat_if::<D>(OreqlSyntaxKind::Identifier); // ACTION
        }
        OreqlSyntaxKind::KeywordSet => {
          self.eat_next_significant_token::<D>(); // SET
          if matches!(
            self.next_significant_kind::<D>(),
            OreqlSyntaxKind::KeywordNull | OreqlSyntaxKind::KeywordDefault
          ) {
            self.eat_next_significant_token::<D>();
            // PostgreSQL 15+: `SET NULL (col1, col2)` / `SET DEFAULT (col1, col2)`
            if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
              self.parse_parenthesized_column_list::<D>();
            }
          }
        }
        _ => {
          self.builder.finish_node(action_node);
          break;
        }
      }
      self.builder.finish_node(action_node);
    }
  }

  /// [Dispatch handler] Parse `ON CONFLICT <action>` constraint modifier (wired via `constraint_modifiers`)
  pub fn parse_constraint_on_conflict_modifier<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOn));
    self.eat_next_significant_token::<D>(); // ON
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordConflict));
    self.eat_next_significant_token::<D>(); // CONFLICT
    if !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::Comma
        | OreqlSyntaxKind::RParen
        | OreqlSyntaxKind::Semicolon
        | OreqlSyntaxKind::CustomStatementDelimiter
        | OreqlSyntaxKind::Eof
    ) {
      self.eat_next_significant_token::<D>(); // ROLLBACK / ABORT / FAIL / IGNORE / REPLACE
    }
  }

  /// Peek past `CONSTRAINT <name>` and dispatch to the concrete constraint handler in `constraints`
  pub(super) fn dispatch_named_constraint<D: DialectParser>(
    &mut self,
    constraints: &SyntaxDispatchTable,
  ) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordConstraint));
    // Peek past `CONSTRAINT <name>` (2 significant tokens) to the constraint body
    let body_raw_index = self.get_token_index_of_nth_significant::<D>(2);
    let body_kind = self.peek_nth_token::<D>(body_raw_index).kind;
    if body_kind != OreqlSyntaxKind::Eof
      && body_kind != OreqlSyntaxKind::KeywordConstraint
      && let Some((entry, _)) = constraints.match_prefix_from::<D>(self, body_raw_index)
      && let Some(parse_fn) = entry.parse_fn
    {
      parse_fn(self);
      return;
    }
    // Malformed `CONSTRAINT <name>` without a following constraint body
    self.eat_optional_constraint_name::<D>();
    let peek = self.peek_next_significant_token::<D>();
    let start = peek.string.start_byte_offset;
    let end = peek.string.end_byte_offset;
    self.emit_error(
      OreqlDiagnosticKind::UnexpectedToken,
      start,
      end,
    );
  }

  /// Consume an optional leading `CONSTRAINT <name>` into a [`OreqlSyntaxKind::ConstraintName`] child node
  pub(crate) fn eat_optional_constraint_name<D: DialectParser>(&mut self) {
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordConstraint) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // CONSTRAINT
      D::parse_identifier(self);
      self.builder.finish_node(OreqlSyntaxKind::ConstraintName);
    }
  }

  /// Parse trailing constraint modifiers using the provided dispatch table
  pub(crate) fn parse_constraint_modifiers<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Dispatch handler] Parse `[NOT] DEFERRABLE` constraint modifier (wired via `constraint_modifiers`)
  pub fn parse_deferability_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_if::<D>(OreqlSyntaxKind::KeywordNot); // optional NOT
    self.eat_next_significant_token::<D>(); // DEFERRABLE
    self
      .builder
      .finish_node(OreqlSyntaxKind::DeferrabilityClause);
  }

  /// [Dispatch handler] Parse `INITIALLY { DEFERRED | IMMEDIATE }` constraint modifier (wired via `constraint_modifiers`)
  pub fn parse_initially_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // INITIALLY
    self.eat_next_significant_token::<D>(); // DEFERRED or IMMEDIATE
    self.builder.finish_node(OreqlSyntaxKind::InitiallyClause);
  }

  /// [Dispatch handler] Parse `[NOT] ENFORCED` constraint modifier (wired via `constraint_modifiers`)
  pub fn parse_enforced_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_if::<D>(OreqlSyntaxKind::KeywordNot); // optional NOT
    self.eat_next_significant_token::<D>(); // ENFORCED
    self.builder.finish_node(OreqlSyntaxKind::EnforcedClause);
  }

  /// [Dispatch handler] Parse `NO INHERIT` constraint modifier (wired via `constraint_modifiers`)
  pub fn parse_no_inherit_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // NO
    self.eat_next_significant_token::<D>(); // INHERIT
    self.builder.finish_node(OreqlSyntaxKind::NoInheritClause);
  }

  /// Parse a parenthesized column/expression list `(col1 [ASC|DESC], (a + b), ...)`
  pub(crate) fn parse_parenthesized_column_list<D: DialectParser>(&mut self) {
    if !self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    ) {
      return;
    }
    while !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::RParen
        | OreqlSyntaxKind::Semicolon
        | OreqlSyntaxKind::CustomStatementDelimiter
        | OreqlSyntaxKind::Eof
    ) {
      self.builder.start_node();
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
        D::parse_expression(self);
      } else {
        D::parse_identifier(self);
        // Optional prefix length, e.g `col(10)` in MySQL indexes
        if self.eat_if::<D>(OreqlSyntaxKind::LParen) {
          D::parse_expression(self);
          self.expect::<D>(
            OreqlSyntaxKind::RParen,
            OreqlDiagnosticKind::ExpectedToken { expected: ")" },
          );
        }
      }
      // Optional sort direction `ASC` / `DESC`
      if matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::KeywordAsc | OreqlSyntaxKind::KeywordDesc
      ) {
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        self.builder.finish_node(OreqlSyntaxKind::OrderByQualifier);
      }
      self.builder.finish_node(OreqlSyntaxKind::OrderedExpression);
      if !matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::Comma
          | OreqlSyntaxKind::RParen
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::Eof
      ) {
        self.synchronize_column_list_item::<D>();
      }
      if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  }

  /// [Dispatch handler] Parse `PERIOD FOR SYSTEM_TIME (begin_col, end_col)` - ISO SQL T151
  pub fn parse_period_for_system_time<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordPeriod));
    self.eat_next_significant_token::<D>(); // PERIOD
    self.eat_next_significant_token::<D>(); // FOR
    // Name: SYSTEM_TIME or user-defined period name
    D::parse_identifier(self);
    // Optional column list: (begin_col, end_col)
    if self.next_significant_kind::<D>() == OreqlSyntaxKind::LParen {
      self.parse_parenthesized_identifier_list::<D>();
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::PeriodForSystemTimeClause);
  }

  /// Synchronize past unexpected tokens inside a parenthesized column list until `,` or `)`
  fn synchronize_column_list_item<D: DialectParser>(&mut self) {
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
}
