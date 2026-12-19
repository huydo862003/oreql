use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// Parse Oracle `START WITH condition`
#[inline]
pub fn parse_oracle_start_with_clause(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // START WITH
  OracleDialect::parse_expression(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::StartWithClause);
}

/// Parse Oracle `CONNECT BY [NOCYCLE] condition`
#[inline]
pub fn parse_oracle_connect_by_clause(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // CONNECT BY
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordNocycle);
  OracleDialect::parse_expression(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::ConnectByClause);
}

/// Parse Oracle `AS OF {TIMESTAMP | SCN} expr` table expression postfix
#[inline]
pub fn parse_oracle_as_of_postfix(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // AS
  context.eat_next_significant_token::<OracleDialect>(); // OF
  if matches!(
    context.next_significant_kind::<OracleDialect>(),
    OreqlSyntaxKind::KeywordTimestamp | OreqlSyntaxKind::Identifier
  ) {
    context.eat_next_significant_token::<OracleDialect>(); // TIMESTAMP / SCN
  }
  OracleDialect::parse_expression(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::TableSampleExpression);
}
