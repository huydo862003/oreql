use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// Parse Oracle `ALTER TABLE ... MODIFY (col type [constraints], ...)`
#[inline]
pub fn parse_oracle_alter_table_modify(context: &mut ParserContext<'_>) {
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
}

/// Parse Oracle `ALTER TABLE ... RENAME CONSTRAINT old_c TO new_c`
#[inline]
pub fn parse_oracle_alter_table_rename_constraint(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordRename));
  context.eat_next_significant_token::<OracleDialect>(); // RENAME
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::KeywordConstraint,
    crate::OreqlDiagnosticKind::ExpectedToken {
      expected: "CONSTRAINT",
    },
  );
  OracleDialect::parse_identifier(context);
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::KeywordTo,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "TO" },
  );
  OracleDialect::parse_identifier(context);
}

/// Parse Oracle `ALTER TABLE ... ADD (col1 type, col2 type, ...)`
#[inline]
pub fn parse_oracle_alter_table_add_parens(context: &mut ParserContext<'_>) {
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
}

/// Parse Oracle `ALTER TABLE ... DROP (col1, col2, ...)`
#[inline]
pub fn parse_oracle_alter_table_drop_parens(context: &mut ParserContext<'_>) {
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
}

/// Parse Oracle `ALTER TABLE ... ENABLE|DISABLE [CONSTRAINT] name`
#[inline]
pub fn parse_oracle_enable_disable_constraint(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // ENABLE / DISABLE
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordConstraint);
  context.builder.start_node();
  OracleDialect::parse_identifier(context);
  context.builder.finish_node(OreqlSyntaxKind::ConstraintName);
}
