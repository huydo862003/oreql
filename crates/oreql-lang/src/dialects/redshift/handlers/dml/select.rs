use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ExpressionConfig, ParserContext};
use crate::dialects::RedshiftDialect;

/// [Dispatch handler] Parse Redshift `START WITH condition` (wired via `select_post_from_clauses`)
#[inline]
pub fn parse_redshift_start_with_clause(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // START WITH
  RedshiftDialect::parse_expression(context);
  context.builder.finish_node(StartWithClause);
}

/// [Dispatch handler] Parse Redshift `CONNECT BY [NOCYCLE] condition` (wired via `select_post_from_clauses`)
#[inline]
pub fn parse_redshift_connect_by_clause(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // CONNECT BY
  context.eat_if::<RedshiftDialect>(KeywordNocycle);
  RedshiftDialect::parse_expression(context);
  context.builder.finish_node(ConnectByClause);
}

/// [Dispatch handler] Parse Redshift `APPROXIMATE COUNT(DISTINCT col)` expression (wired via `expression_prefix_atoms`)
#[inline]
pub fn parse_redshift_approximate_count_distinct(
  context: &mut ParserContext<'_>,
  config: &ExpressionConfig,
) {
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // APPROXIMATE
  // Parse COUNT(DISTINCT col) as the inner expression
  context.parse_expression_binding_power::<RedshiftDialect>(config, 100);
  context.builder.finish_node(UnaryExpression);
}

/// [Dispatch handler] Parse Redshift `PRIOR expr` prefix unary operator (wired via `expression_prefix_atoms`)
#[inline]
pub fn parse_redshift_prior_prefix(context: &mut ParserContext<'_>, config: &ExpressionConfig) {
  context.builder.start_node();
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // PRIOR
  context.builder.finish_node(Operator);
  context.parse_expression_binding_power::<RedshiftDialect>(config, 90);
  context.builder.finish_node(UnaryExpression);
}
