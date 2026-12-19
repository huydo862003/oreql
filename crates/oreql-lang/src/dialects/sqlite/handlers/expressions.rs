use crate::OreqlSyntaxKind;
use crate::base_dialect::{ExpressionConfig, ParserContext};
use crate::dialects::SqliteDialect;

pub fn parse_match_expression(context: &mut ParserContext<'_>, config: &ExpressionConfig) {
  context.eat_next_significant_token::<SqliteDialect>();
  context.parse_expression_binding_power::<SqliteDialect>(config, 51);
  context
    .builder
    .finish_node(OreqlSyntaxKind::MatchExpression);
}

pub fn parse_isnull_expression(context: &mut ParserContext<'_>, _config: &ExpressionConfig) {
  context.builder.start_node();
  context.eat_next_significant_token::<SqliteDialect>();
  context.builder.finish_node(OreqlSyntaxKind::Operator);
  context
    .builder
    .finish_node(OreqlSyntaxKind::UnaryExpression);
}

pub fn parse_notnull_expression(context: &mut ParserContext<'_>, _config: &ExpressionConfig) {
  context.builder.start_node();
  context.eat_next_significant_token::<SqliteDialect>();
  context.builder.finish_node(OreqlSyntaxKind::Operator);
  context
    .builder
    .finish_node(OreqlSyntaxKind::UnaryExpression);
}
