use oreql_utils::TrieMap;

use crate::OreqlSyntaxKind;
use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;
use crate::dialects::parse::parser_config::ColumnDefinitionConflictGroup;
use crate::types::{OreqlSyntaxNodeId, SyntaxDispatchTable, SyntaxKindSet};

impl ParserContext<'_> {
  /// Parse a single column definition inside `CREATE TABLE (...)`, e.g `id INT NOT NULL PRIMARY KEY`
  #[inline]
  pub fn parse_column_definition<D: DialectParser>(&mut self) {
    self.builder.start_node(OreqlSyntaxKind::ColumnDefinition);
    D::parse_identifier(self);
    D::parse_data_type(self);
    D::parse_column_constraints(self);
    let node = self.builder.finish_node(OreqlSyntaxKind::ColumnDefinition);
    D::parse_column_definition_check_conflict_groups(self, node);
  }

  /// Parse all column-level constraints using the dialect's column constraint dispatch table
  #[inline]
  pub fn parse_column_constraints<D: DialectParser>(&mut self, config: &ColumnConstraintsConfig) {
    self.parse_with_dispatch_table::<D, _>(config.constraints);
  }

  /// Check for conflicting constraint groups on a [`ColumnDefinition`](OreqlSyntaxKind::ColumnDefinition)
  #[inline]
  pub fn parse_column_definition_check_conflict_groups(
    &mut self,
    config: &ColumnDefinitionConflictGroupsConfig,
    node_id: OreqlSyntaxNodeId,
  ) {
    self.check_conflict_groups(config.conflict_groups, node_id);
  }

  /// Parse `NOT NULL` column constraint
  #[inline]
  pub fn parse_column_not_null_constraint<D: DialectParser>(&mut self) {
    self.builder.start_node(OreqlSyntaxKind::NotNullConstraint);
    D::eat_next_significant_token(self); // NOT
    D::eat_next_significant_token(self); // NULL
    self.builder.finish_node(OreqlSyntaxKind::NotNullConstraint);
  }

  /// Parse `NULL` column constraint
  #[inline]
  pub fn parse_column_null_constraint<D: DialectParser>(&mut self) {
    self.builder.start_node(OreqlSyntaxKind::NullConstraint);
    D::eat_next_significant_token(self); // NULL
    self.builder.finish_node(OreqlSyntaxKind::NullConstraint);
  }

  /// Parse inline `PRIMARY KEY` column constraint
  #[inline]
  pub fn parse_column_primary_key_constraint<D: DialectParser>(&mut self) {
    self
      .builder
      .start_node(OreqlSyntaxKind::PrimaryKeyConstraint);
    D::eat_next_significant_token(self); // PRIMARY KEY
    self
      .builder
      .finish_node(OreqlSyntaxKind::PrimaryKeyConstraint);
  }

  /// Parse inline `UNIQUE` column constraint
  #[inline]
  pub fn parse_column_unique_constraint<D: DialectParser>(&mut self) {
    self.builder.start_node(OreqlSyntaxKind::UniqueConstraint);
    D::eat_next_significant_token(self); // UNIQUE
    self.builder.finish_node(OreqlSyntaxKind::UniqueConstraint);
  }

  /// Parse `DEFAULT <expr>` column constraint
  #[inline]
  pub fn parse_column_default_constraint<D: DialectParser>(&mut self) {
    self.builder.start_node(OreqlSyntaxKind::DefaultConstraint);
    D::eat_next_significant_token(self); // DEFAULT
    D::parse_expression(self);
    self.builder.finish_node(OreqlSyntaxKind::DefaultConstraint);
  }

  /// Parse `CHECK (<expr>)` column constraint
  #[inline]
  pub fn parse_column_check_constraint<D: DialectParser>(&mut self) {
    self.builder.start_node(OreqlSyntaxKind::CheckConstraint);
    D::eat_next_significant_token(self); // CHECK
    D::parse_expression(self);
    self.builder.finish_node(OreqlSyntaxKind::CheckConstraint);
  }

  /// Parse `REFERENCES table [(cols)] [ON DELETE|UPDATE action]...` column constraint
  #[inline]
  pub fn parse_column_references_constraint<D: DialectParser>(&mut self) {
    self.parse_references_constraint::<D>();
  }

  /// Parse `AUTO_INCREMENT` / `AUTOINCREMENT` column constraint
  #[inline]
  pub fn parse_column_auto_increment_constraint<D: DialectParser>(&mut self) {
    self
      .builder
      .start_node(OreqlSyntaxKind::AutoIncrementConstraint);
    D::eat_next_significant_token(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::AutoIncrementConstraint);
  }

  /// Parse `GENERATED [ALWAYS | BY DEFAULT] AS IDENTITY [(...)]` or `IDENTITY [(...)]`
  #[inline]
  pub fn parse_column_identity_constraint<D: DialectParser>(&mut self) {
    self.builder.start_node(OreqlSyntaxKind::IdentityConstraint);
    while !matches!(
      D::peek_next_significant_token(self).kind,
      OreqlSyntaxKind::KeywordIdentity | OreqlSyntaxKind::Eof
    ) {
      D::eat_next_significant_token(self);
    }
    if D::peek_next_significant_token(self).kind == OreqlSyntaxKind::KeywordIdentity {
      D::eat_next_significant_token(self); // IDENTITY
    }
    if D::peek_next_significant_token(self).kind == OreqlSyntaxKind::LParen {
      D::parse_expression(self);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::IdentityConstraint);
  }

  /// Parse `GENERATED [ALWAYS | BY DEFAULT] AS (<expr>) [STORED | VIRTUAL]`
  #[inline]
  pub fn parse_column_generated_constraint<D: DialectParser>(
    &mut self,
    config: &ColumnGeneratedConstraintConfig,
  ) {
    self
      .builder
      .start_node(OreqlSyntaxKind::GeneratedConstraint);
    while !matches!(
      D::peek_next_significant_token(self).kind,
      OreqlSyntaxKind::KeywordAs | OreqlSyntaxKind::Eof
    ) {
      D::eat_next_significant_token(self);
    }
    if D::peek_next_significant_token(self).kind == OreqlSyntaxKind::KeywordAs {
      D::eat_next_significant_token(self); // AS
    }
    D::parse_expression(self);
    if config
      .storage_keywords
      .contains(D::peek_next_significant_token(self).kind)
    {
      D::eat_next_significant_token(self);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::GeneratedConstraint);
  }

  /// Parse `COLLATE <collation>` column constraint
  #[inline]
  pub fn parse_column_collate_constraint<D: DialectParser>(&mut self) {
    self.builder.start_node(OreqlSyntaxKind::CollateConstraint);
    D::eat_next_significant_token(self); // COLLATE
    D::parse_identifier(self);
    self.builder.finish_node(OreqlSyntaxKind::CollateConstraint);
  }

  /// Parse `COMMENT '<text>'` column constraint
  #[inline]
  pub fn parse_column_comment_constraint<D: DialectParser>(&mut self) {
    self.builder.start_node(OreqlSyntaxKind::CommentConstraint);
    D::eat_next_significant_token(self); // COMMENT
    D::parse_expression(self);
    self.builder.finish_node(OreqlSyntaxKind::CommentConstraint);
  }

  /// Parse `CHARACTER SET <charset>` column constraint
  #[inline]
  pub fn parse_column_character_set_constraint<D: DialectParser>(&mut self) {
    self
      .builder
      .start_node(OreqlSyntaxKind::CharacterSetConstraint);
    D::eat_next_significant_token(self); // CHARACTER SET
    D::parse_identifier(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::CharacterSetConstraint);
  }

  /// Parse `ON UPDATE <expr>` column constraint
  #[inline]
  pub fn parse_column_on_update_constraint<D: DialectParser>(&mut self) {
    self.builder.start_node(OreqlSyntaxKind::OnUpdateConstraint);
    D::eat_next_significant_token(self); // ON
    D::eat_next_significant_token(self); // UPDATE
    D::parse_expression(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::OnUpdateConstraint);
  }

  /// Parse `CONSTRAINT <name> <constraint>` column constraint
  #[inline]
  pub fn parse_column_named_constraint<D: DialectParser>(
    &mut self,
    config: &ColumnConstraintsConfig,
  ) {
    self.builder.start_node(OreqlSyntaxKind::NamedConstraint);
    D::eat_next_significant_token(self); // CONSTRAINT
    D::parse_identifier(self);
    if let Some((entry, matched_count)) = config.constraints.match_prefix::<D>(self) {
      if let Some(parse_fn) = entry.parse_fn {
        parse_fn(self);
      } else {
        for _ in 0..matched_count {
          D::eat_next_significant_token(self);
        }
      }
    }
    self.builder.finish_node(OreqlSyntaxKind::NamedConstraint);
  }
}

/* Per-method config wrappers */

pub struct ColumnConstraintsConfig<'a> {
  pub constraints: &'a SyntaxDispatchTable<ColumnDefinitionConflictGroup>,
}

pub struct ColumnDefinitionConflictGroupsConfig<'a> {
  pub conflict_groups: &'a TrieMap<OreqlSyntaxKind, ColumnDefinitionConflictGroup>,
}

pub struct ColumnGeneratedConstraintConfig {
  pub storage_keywords: SyntaxKindSet,
}
