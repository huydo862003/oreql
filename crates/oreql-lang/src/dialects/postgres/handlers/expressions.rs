use crate::OreqlSyntaxKind;
use crate::base_dialect::{ExpressionConfig, ParserContext};
use crate::dialects::PostgresDialect;

/// `expr -> path`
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

/// `expr ->> path`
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
