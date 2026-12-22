use crate::OreqlSyntaxKind;
use crate::base_dialect::{ExpressionConfig, ParserContext};
use crate::dialects::PostgresDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse Postgres trigger `WHEN (condition)` clause
/// (wired via `create_trigger_body_clauses`)
pub fn parse_trigger_when_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordWhen));
  context.builder.start_node();
  context.eat_next_significant_token::<PostgresDialect>(); // WHEN
  // Expect opening paren
  context.eat_next_significant_token::<PostgresDialect>(); // (
  // Parse the condition expression inside the parens
  let expr_config = ExpressionConfig::from_dialect::<PostgresDialect>();
  context.parse_expression_binding_power::<PostgresDialect>(&expr_config, 0);
  // Expect closing paren
  context.eat_next_significant_token::<PostgresDialect>(); // )
  context.builder.finish_node(OreqlSyntaxKind::WhenClause);
}
