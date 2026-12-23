use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `ALTER TABLE ... MODIFY (col type [constraints], ...)`
#[inline]
pub fn parse_oracle_alter_table_modify(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordModify));
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // MODIFY
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::LParen) {
    if !context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::RParen) {
      OracleDialect::parse_non_cta_column_definition(context);
      while context.eat_if::<OracleDialect>(OreqlSyntaxKind::Comma) {
        OracleDialect::parse_non_cta_column_definition(context);
      }
    }
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::RParen);
  } else {
    OracleDialect::parse_non_cta_column_definition(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleAlterModifyClause);
}

/// [Dispatch handler] Parse Oracle `ALTER TABLE ... ADD (col1 type, col2 type, ...)`
#[inline]
pub fn parse_oracle_alter_table_add_parens(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordAdd));
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // ADD
  context.eat_next_significant_token::<OracleDialect>(); // (
  if !context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::RParen) {
    loop {
      OracleDialect::parse_cta_column_definition(context);
      if !context.eat_if::<OracleDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
  }
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::RParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTableAddColumnClause);
}

/// [Dispatch handler] Parse Oracle `ALTER TABLE ... DROP (col1, col2, ...)`
#[inline]
pub fn parse_oracle_alter_table_drop_parens(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordDrop));
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // DROP
  context.eat_next_significant_token::<OracleDialect>(); // (
  if !context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::RParen) {
    loop {
      OracleDialect::parse_identifier(context);
      if !context.eat_if::<OracleDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
  }
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::RParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTableDropColumnClause);
}

/// [Dispatch handler] Parse Oracle `ALTER TABLE ... ENABLE [CONSTRAINT] name`
#[inline]
pub fn parse_oracle_enable_constraint(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // ENABLE
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordConstraint);
  context.builder.start_node();
  OracleDialect::parse_identifier(context);
  context.builder.finish_node(OreqlSyntaxKind::ConstraintName);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterEnableConstraintClause);
}

/// [Dispatch handler] Parse Oracle `ALTER TABLE ... DISABLE [CONSTRAINT] name`
#[inline]
pub fn parse_oracle_disable_constraint(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // DISABLE
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordConstraint);
  context.builder.start_node();
  OracleDialect::parse_identifier(context);
  context.builder.finish_node(OreqlSyntaxKind::ConstraintName);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterDisableConstraintClause);
}
