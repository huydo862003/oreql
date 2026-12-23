use crate::OreqlSyntaxKind;
use crate::base_dialect::{ExpressionConfig, ParserContext};
use crate::dialects::PostgresDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse `WITH ORDINALITY` table expression postfix
/// (wired via `table_expression_postfix_clauses`)
pub fn parse_with_ordinality_postfix(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordWith));
  context.eat_next_significant_token::<PostgresDialect>(); // WITH
  context.eat_next_significant_token::<PostgresDialect>(); // ORDINALITY
  context
    .builder
    .finish_node(OreqlSyntaxKind::TableOrdinalityExpression);
}

/// [Dispatch handler] `expr -> path` JSON access (wired via infix operator table)
pub fn parse_json_access_expression(
  context: &mut ParserContext<'_>,
  config: &ExpressionConfig<'_>,
) {
  context.eat_next_significant_token::<PostgresDialect>(); // ->
  context.parse_expression_binding_power::<PostgresDialect>(config, 10);
  context
    .builder
    .finish_node(OreqlSyntaxKind::JsonAccessExpression);
}

/// [Dispatch handler] `expr ->> path` JSON access text (wired via infix operator table)
pub fn parse_json_access_text_expression(
  context: &mut ParserContext<'_>,
  config: &ExpressionConfig<'_>,
) {
  context.eat_next_significant_token::<PostgresDialect>(); // ->>
  context.parse_expression_binding_power::<PostgresDialect>(config, 10);
  context
    .builder
    .finish_node(OreqlSyntaxKind::JsonAccessTextExpression);
}
