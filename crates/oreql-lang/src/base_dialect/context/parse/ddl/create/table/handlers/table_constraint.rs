//! Dispatch-table handlers for table-level constraints and inline indexes inside `CREATE TABLE (...)`

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

/// Shared feature flags for key/index constraints (`PRIMARY KEY`, `UNIQUE`, `FOREIGN KEY`, `INDEX`)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeyConstraintFeatures(u8);

impl KeyConstraintFeatures {
  pub const NONE: Self = Self(0);
  /// Allow `ASC | DESC` on inline `PRIMARY KEY`
  pub const SORT_ORDER: Self = Self(1 << 0);
  /// Allow `USING <method>`
  pub const USING_METHOD: Self = Self(1 << 1);
  /// Allow `INCLUDE (<cols>)`
  pub const INCLUDE_COLUMNS: Self = Self(1 << 2);
  /// Allow `NULLS [NOT] DISTINCT` on `UNIQUE`
  pub const NULLS_DISTINCT: Self = Self(1 << 3);
  /// Allow `UNIQUE KEY` / `UNIQUE INDEX`
  pub const KEY_OR_INDEX: Self = Self(1 << 4);
  /// Allow inline MySQL constraint/index name before `(`
  pub const INLINE_NAME: Self = Self(1 << 5);
  pub const ALL: Self = Self(
    Self::SORT_ORDER.0
      | Self::USING_METHOD.0
      | Self::INCLUDE_COLUMNS.0
      | Self::NULLS_DISTINCT.0
      | Self::KEY_OR_INDEX.0
      | Self::INLINE_NAME.0,
  );

  #[inline]
  pub const fn contains(self, other: Self) -> bool {
    (self.0 & other.0) == other.0
  }
}

pub struct KeyConstraintConfig<'a> {
  pub constraint_modifiers: Option<&'a SyntaxDispatchTable>,
  pub features: KeyConstraintFeatures,
}

impl<'a> KeyConstraintConfig<'a> {
  pub const fn all(constraint_modifiers: &'a SyntaxDispatchTable) -> Self {
    Self {
      constraint_modifiers: Some(constraint_modifiers),
      features: KeyConstraintFeatures::ALL,
    }
  }

  pub const fn index_all() -> Self {
    Self {
      constraint_modifiers: None,
      features: KeyConstraintFeatures::ALL,
    }
  }
}

impl ParserContext<'_> {
  /// [Dispatch handler] Parse `CONSTRAINT <name> <table_constraint>` (wired via `table_constraints`)
  #[inline]
  pub fn parse_table_named_constraint<D: DialectParser>(
    &mut self,
    table_constraints: &SyntaxDispatchTable,
  ) {
    self.dispatch_named_constraint::<D>(table_constraints);
  }

  /// [Dispatch handler] Parse table-level `PRIMARY KEY [USING <method>] (<cols>) [INCLUDE (<cols>)] [modifiers]` (wired via `table_constraints`)
  #[inline]
  pub fn parse_table_primary_key_constraint<D: DialectParser>(
    &mut self,
    config: &KeyConstraintConfig,
  ) {
    self.builder.start_node();
    self.eat_optional_constraint_name::<D>();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordPrimaryKey));
    self.eat_next_significant_token::<D>(); // PRIMARY KEY
    if config
      .features
      .contains(KeyConstraintFeatures::USING_METHOD)
      && self.eat_if::<D>(OreqlSyntaxKind::KeywordUsing)
    {
      D::parse_identifier(self);
    }
    self.parse_parenthesized_column_list::<D>();
    if config
      .features
      .contains(KeyConstraintFeatures::INCLUDE_COLUMNS)
      && self.eat_if::<D>(OreqlSyntaxKind::KeywordInclude)
    {
      self.parse_parenthesized_column_list::<D>();
    }
    if let Some(modifiers) = config.constraint_modifiers {
      self.parse_constraint_modifiers::<D>(modifiers);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::PrimaryKeyConstraint);
  }

  /// [Dispatch handler] Parse table-level `UNIQUE [NULLS [NOT] DISTINCT] [KEY|INDEX] [name] [USING <method>] (<cols>) [INCLUDE (<cols>)] [modifiers]` (wired via `table_constraints`)
  #[inline]
  pub fn parse_table_unique_constraint<D: DialectParser>(&mut self, config: &KeyConstraintConfig) {
    self.builder.start_node();
    self.eat_optional_constraint_name::<D>();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordUnique));
    self.eat_next_significant_token::<D>(); // UNIQUE
    if config
      .features
      .contains(KeyConstraintFeatures::NULLS_DISTINCT)
      && self.eat_if::<D>(OreqlSyntaxKind::KeywordNulls)
    {
      self.eat_if::<D>(OreqlSyntaxKind::KeywordNot);
      self.eat_if::<D>(OreqlSyntaxKind::KeywordDistinct);
    }
    if config
      .features
      .contains(KeyConstraintFeatures::KEY_OR_INDEX)
      && matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::KeywordKey | OreqlSyntaxKind::KeywordIndex
      )
    {
      self.eat_next_significant_token::<D>();
    }
    // Optional index/constraint name before `(` or `USING`
    if config.features.contains(KeyConstraintFeatures::INLINE_NAME)
      && !matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::LParen | OreqlSyntaxKind::KeywordUsing
      )
    {
      self.builder.start_node();
      D::parse_identifier(self);
      self.builder.finish_node(OreqlSyntaxKind::ConstraintName);
    }
    if config
      .features
      .contains(KeyConstraintFeatures::USING_METHOD)
      && self.eat_if::<D>(OreqlSyntaxKind::KeywordUsing)
    {
      D::parse_identifier(self);
    }
    self.parse_parenthesized_column_list::<D>();
    if config
      .features
      .contains(KeyConstraintFeatures::INCLUDE_COLUMNS)
      && self.eat_if::<D>(OreqlSyntaxKind::KeywordInclude)
    {
      self.parse_parenthesized_column_list::<D>();
    }
    if let Some(modifiers) = config.constraint_modifiers {
      self.parse_constraint_modifiers::<D>(modifiers);
    }
    self.builder.finish_node(OreqlSyntaxKind::UniqueConstraint);
  }

  /// [Dispatch handler] Parse table-level `FOREIGN KEY [name] (<cols>) REFERENCES <table> [(cols)] [MATCH ...] [ON ...] [modifiers]` (wired via `table_constraints`)
  #[inline]
  pub fn parse_table_foreign_key_constraint<D: DialectParser>(
    &mut self,
    config: &KeyConstraintConfig,
  ) {
    self.builder.start_node();
    self.eat_optional_constraint_name::<D>();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordForeignKey));
    self.eat_next_significant_token::<D>(); // FOREIGN KEY
    // Optional constraint name before `(` (MySQL)
    if config.features.contains(KeyConstraintFeatures::INLINE_NAME)
      && !self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen)
    {
      self.builder.start_node();
      D::parse_identifier(self);
      self.builder.finish_node(OreqlSyntaxKind::ConstraintName);
    }
    self.parse_parenthesized_column_list::<D>();
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordReferences) {
      self.parse_references_constraint::<D>(config.constraint_modifiers);
    }
    if let Some(modifiers) = config.constraint_modifiers {
      self.parse_constraint_modifiers::<D>(modifiers);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::ForeignKeyConstraint);
  }

  /// [Dispatch handler] Parse table-level `CHECK (<expr>) [modifiers]` (wired via `table_constraints`)
  #[inline]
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

  /// [Dispatch handler] Parse inline `[FULLTEXT | SPATIAL] INDEX | KEY [name] [USING <method>] (<cols>) [USING <method>]` (wired via `table_constraints`)
  #[inline]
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
    if config
      .features
      .contains(KeyConstraintFeatures::USING_METHOD)
      && self.eat_if::<D>(OreqlSyntaxKind::KeywordUsing)
    {
      D::parse_identifier(self);
    }
    self.parse_parenthesized_column_list::<D>();
    if config
      .features
      .contains(KeyConstraintFeatures::USING_METHOD)
      && self.eat_if::<D>(OreqlSyntaxKind::KeywordUsing)
    {
      D::parse_identifier(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::IndexDefinition);
  }

  /// [Dispatch handler] Parse table-level `EXCLUDE [USING <method>] (<expr>) [modifiers]` (wired via `table_constraints`)
  #[inline]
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
    D::parse_expression(self);
    self.parse_constraint_modifiers::<D>(constraint_modifiers);
    self.builder.finish_node(OreqlSyntaxKind::ExcludeConstraint);
  }

  /// Parse `REFERENCES table [(cols)] [MATCH ...] [ON DELETE|UPDATE action]... [modifiers]`
  #[inline]
  pub(super) fn parse_references_constraint<D: DialectParser>(
    &mut self,
    constraint_modifiers: Option<&SyntaxDispatchTable>,
  ) {
    self.builder.start_node();
    self.eat_optional_constraint_name::<D>();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordReferences));
    self.eat_next_significant_token::<D>(); // REFERENCES
    D::parse_table_reference(self);
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.parse_parenthesized_column_list::<D>();
    }
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordMatch)
      && matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::KeywordFull | OreqlSyntaxKind::Identifier
      )
    {
      self.eat_next_significant_token::<D>(); // FULL / PARTIAL / SIMPLE
    }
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
    if let Some(modifiers) = constraint_modifiers {
      self.parse_constraint_modifiers::<D>(modifiers);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::ReferencesConstraint);
  }

  /// [Dispatch handler] Parse `ON CONFLICT <action>` constraint modifier (wired via `constraint_modifiers`)
  #[inline]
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
  #[inline]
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
  #[inline]
  pub(super) fn eat_optional_constraint_name<D: DialectParser>(&mut self) {
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordConstraint) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // CONSTRAINT
      D::parse_identifier(self);
      self.builder.finish_node(OreqlSyntaxKind::ConstraintName);
    }
  }

  /// Parse trailing constraint modifiers using the provided dispatch table
  #[inline]
  pub(super) fn parse_constraint_modifiers<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_repeatable_dispatch::<D>(modifiers);
  }

  /// Parse a parenthesized column/expression list `(col1 [ASC|DESC], (a + b), ...)`
  #[inline]
  pub(super) fn parse_parenthesized_column_list<D: DialectParser>(&mut self) {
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
        self.builder.start_node();
        D::parse_identifier(self);
        self.builder.finish_node(OreqlSyntaxKind::ColumnReference);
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

  /// Synchronize past unexpected tokens inside a parenthesized column list until `,` or `)`
  #[inline]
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
