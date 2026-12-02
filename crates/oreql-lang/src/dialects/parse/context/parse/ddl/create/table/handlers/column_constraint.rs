//! Dispatch-table handlers for column-level constraints inside `CREATE TABLE (...)`.

use crate::OreqlSyntaxKind;
use crate::dialects::parse::DialectParser;
use crate::dialects::parse::configs::{
  ColumnConstraintConfig, ColumnConstraintValue, ColumnGeneratedConstraintConfig,
  KeyConstraintConfig, KeyConstraintFeatures,
};
use crate::dialects::parse::context::ParserContext;
use crate::types::SyntaxDispatchTable;

impl ParserContext<'_> {
  /// [Dispatch handler] Parse a column constraint configured by [`ColumnConstraintConfig`] (wired via `column_constraints`)
  #[inline]
  pub fn parse_simple_column_constraint<D: DialectParser>(
    &mut self,
    config: &ColumnConstraintConfig,
  ) {
    debug_assert!(config.prefix_tokens > 0);
    self.builder.start_node(config.node_kind);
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
    self
      .builder
      .start_node(OreqlSyntaxKind::PrimaryKeyConstraint);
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
    self.builder.start_node(OreqlSyntaxKind::IdentityConstraint);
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
      D::parse_expression(self);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::IdentityConstraint);
  }

  /// [Dispatch handler] Parse `GENERATED [ALWAYS | BY DEFAULT] AS (<expr>) [STORED | VIRTUAL]` (wired via `column_constraints`)
  #[inline]
  pub fn parse_column_generated_constraint<D: DialectParser>(
    &mut self,
    config: &ColumnGeneratedConstraintConfig,
  ) {
    self
      .builder
      .start_node(OreqlSyntaxKind::GeneratedConstraint);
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
      .finish_node(OreqlSyntaxKind::GeneratedConstraint);
  }

  /// [Dispatch handler] Parse bare `AS (<expr>) [STORED | VIRTUAL]` computed column (wired via `column_constraints`)
  #[inline]
  pub fn parse_column_as_generated_constraint<D: DialectParser>(
    &mut self,
    config: &ColumnGeneratedConstraintConfig,
  ) {
    self
      .builder
      .start_node(OreqlSyntaxKind::GeneratedConstraint);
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
      .finish_node(OreqlSyntaxKind::GeneratedConstraint);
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
