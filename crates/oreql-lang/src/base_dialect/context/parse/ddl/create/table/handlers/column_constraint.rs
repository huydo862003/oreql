//! Dispatch-table handlers for column-level constraints inside `CREATE TABLE (...)`.

use crate::OreqlSyntaxKind;
use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;

use super::table_constraint::{KeyConstraintConfig, KeyConstraintFeatures};

pub struct ColumnGeneratedConstraintConfig<'a> {
  pub storage_keywords: &'a [OreqlSyntaxKind],
}

/// Value shape parsed after a column constraint keyword prefix
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnConstraintValue {
  /// Keyword-only constraint, e.g `NOT NULL`, `NULL`, `AUTO_INCREMENT`, `VISIBLE`
  None,
  /// Single expression, e.g `DEFAULT 0`, `CHECK (x > 0)`, `COMMENT 'hi'`, `OPTIONS (...)`
  Expression,
  /// Single identifier, e.g `COLLATE utf8mb4`, `CHARACTER SET utf8`
  Identifier,
}

/// Config for [`ParserContext::parse_simple_column_constraint`](crate::base_dialect::ParserContext::parse_simple_column_constraint)
#[derive(Clone, Copy)]
pub struct ColumnConstraintConfig<'a> {
  pub node_kind: OreqlSyntaxKind,
  pub prefix_tokens: usize,
  pub value: ColumnConstraintValue,
  pub constraint_modifiers: Option<&'a SyntaxDispatchTable>,
}

impl<'a> ColumnConstraintConfig<'a> {
  pub const fn flag(
    node_kind: OreqlSyntaxKind,
    prefix_tokens: usize,
    constraint_modifiers: Option<&'a SyntaxDispatchTable>,
  ) -> Self {
    Self {
      node_kind,
      prefix_tokens,
      value: ColumnConstraintValue::None,
      constraint_modifiers,
    }
  }

  pub const fn expr(
    node_kind: OreqlSyntaxKind,
    prefix_tokens: usize,
    constraint_modifiers: Option<&'a SyntaxDispatchTable>,
  ) -> Self {
    Self {
      node_kind,
      prefix_tokens,
      value: ColumnConstraintValue::Expression,
      constraint_modifiers,
    }
  }

  pub const fn ident(node_kind: OreqlSyntaxKind, prefix_tokens: usize) -> Self {
    Self {
      node_kind,
      prefix_tokens,
      value: ColumnConstraintValue::Identifier,
      constraint_modifiers: None,
    }
  }
}

impl ParserContext<'_> {
  /// [Dispatch handler] Parse a column constraint configured by [`ColumnConstraintConfig`] (wired via `column_constraints`)
  #[inline]
  pub fn parse_simple_column_constraint<D: DialectParser>(
    &mut self,
    config: &ColumnConstraintConfig,
  ) {
    debug_assert!(config.prefix_tokens > 0);
    self.builder.start_node();
    self.eat_optional_constraint_name::<D>();
    for _ in 0..config.prefix_tokens {
      debug_assert!(!self.is_at_significant_kind::<D>(OreqlSyntaxKind::Eof));
      self.eat_next_significant_token::<D>();
    }
    match config.value {
      ColumnConstraintValue::None => {}
      ColumnConstraintValue::Expression => D::parse_expression(self),
      ColumnConstraintValue::Identifier => D::parse_identifier(self),
    }
    if let Some(modifiers) = config.constraint_modifiers {
      self.parse_constraint_modifiers::<D>(modifiers);
    }
    self.builder.finish_node(config.node_kind);
  }

  /// [Dispatch handler] Parse inline `PRIMARY KEY [ASC | DESC]` column constraint (wired via `column_constraints`)
  #[inline]
  pub fn parse_column_primary_key_constraint<D: DialectParser>(
    &mut self,
    config: &KeyConstraintConfig,
  ) {
    self.builder.start_node();
    self.eat_optional_constraint_name::<D>();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordPrimaryKey));
    self.eat_next_significant_token::<D>(); // PRIMARY KEY
    if config.features.contains(KeyConstraintFeatures::SORT_ORDER)
      && matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::KeywordAsc | OreqlSyntaxKind::KeywordDesc
      )
    {
      self.eat_next_significant_token::<D>();
    }
    if let Some(modifiers) = config.constraint_modifiers {
      self.parse_constraint_modifiers::<D>(modifiers);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::PrimaryKeyConstraint);
  }

  /// [Dispatch handler] Parse `REFERENCES table [(cols)] [ON DELETE|UPDATE action]...` column constraint (wired via `column_constraints`)
  #[inline]
  pub fn parse_column_references_constraint<D: DialectParser>(
    &mut self,
    constraint_modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_references_constraint::<D>(Some(constraint_modifiers));
  }

  /// [Dispatch handler] Parse `GENERATED [ALWAYS | BY DEFAULT] AS IDENTITY [(...)]` or `IDENTITY [(...)]` (wired via `column_constraints`)
  #[inline]
  pub fn parse_column_identity_constraint<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_optional_constraint_name::<D>();
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordIdentity | OreqlSyntaxKind::KeywordGenerated
    ));
    while !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordIdentity | OreqlSyntaxKind::Eof
    ) {
      self.eat_next_significant_token::<D>();
    }
    self.eat_if::<D>(OreqlSyntaxKind::KeywordIdentity);
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      let after_left_paren = self.get_token_index_of_nth_significant::<D>(1);
      let sequence_props = &D::parser_config().create_sequence_properties;
      if sequence_props
        .match_prefix_from::<D>(self, after_left_paren)
        .is_some()
      {
        self.builder.start_node();
        self.eat_next_significant_token::<D>(); // (
        self.parse_repeatable_dispatch::<D>(sequence_props);
        self.expect::<D>(
          OreqlSyntaxKind::RParen,
          crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
        );
        self.builder.finish_node(OreqlSyntaxKind::ParenExpression);
      } else {
        D::parse_expression(self);
      }
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::GeneratedIdentityConstraint);
  }

  /// [Dispatch handler] Parse `GENERATED [ALWAYS | BY DEFAULT] AS (<expr>) [STORED | VIRTUAL]` (wired via `column_constraints`)
  #[inline]
  pub fn parse_column_generated_constraint<D: DialectParser>(
    &mut self,
    config: &ColumnGeneratedConstraintConfig,
  ) {
    self.builder.start_node();
    self.eat_optional_constraint_name::<D>();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordGenerated));
    while !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordAs | OreqlSyntaxKind::Eof
    ) {
      self.eat_next_significant_token::<D>();
    }
    self.eat_if::<D>(OreqlSyntaxKind::KeywordAs);
    D::parse_expression(self);
    if config
      .storage_keywords
      .contains(&self.next_significant_kind::<D>())
    {
      self.eat_next_significant_token::<D>();
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::GeneratedExpressionConstraint);
  }

  /// [Dispatch handler] Parse `GENERATED [ALWAYS] AS ROW { START | END } [HIDDEN]` temporal row event constraint (wired via `column_constraints`)
  #[inline]
  pub fn parse_column_generated_event_constraint<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_optional_constraint_name::<D>();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordGenerated));
    while !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordAs | OreqlSyntaxKind::Eof
    ) {
      self.eat_next_significant_token::<D>();
    }
    self.eat_if::<D>(OreqlSyntaxKind::KeywordAs);
    self.eat_if::<D>(OreqlSyntaxKind::KeywordRow);
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordStart | OreqlSyntaxKind::KeywordEnd | OreqlSyntaxKind::Identifier
    ) {
      self.eat_next_significant_token::<D>();
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::GeneratedRowEventConstraint);
  }

  /// [Dispatch handler] Parse bare `AS (<expr>) [STORED | VIRTUAL]` computed column (wired via `column_constraints`)
  #[inline]
  pub fn parse_column_as_generated_constraint<D: DialectParser>(
    &mut self,
    config: &ColumnGeneratedConstraintConfig,
  ) {
    self.builder.start_node();
    self.eat_optional_constraint_name::<D>();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAs));
    self.eat_next_significant_token::<D>(); // AS
    D::parse_expression(self);
    if config
      .storage_keywords
      .contains(&self.next_significant_kind::<D>())
    {
      self.eat_next_significant_token::<D>();
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::GeneratedExpressionConstraint);
  }

  /// [Dispatch handler] Parse `CONSTRAINT <name> <constraint>` column constraint (wired via `column_constraints`)
  #[inline]
  pub fn parse_column_named_constraint<D: DialectParser>(
    &mut self,
    column_constraints: &SyntaxDispatchTable,
  ) {
    self.dispatch_named_constraint::<D>(column_constraints);
  }
}
