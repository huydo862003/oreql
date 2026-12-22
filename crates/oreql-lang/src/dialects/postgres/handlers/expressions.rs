use crate::OreqlDiagnosticKind;
use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ExpressionConfig, ParserContext};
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

/// [Dispatch handler] Parse `arr[1:3]`, `arr[2:]`, `arr[:3]`, or `arr[1]` subscript/slice
/// Called as a postfix handler AFTER `start_node_at(checkpoint)` was done by the engine
pub fn parse_subscript_or_slice(context: &mut ParserContext<'_>, _config: &ExpressionConfig) {
  debug_assert!(context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::LBracket));
  context.eat_next_significant_token::<PostgresDialect>(); // [

  if context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::Colon) {
    // Open-start slice: [:n]
    context.eat_next_significant_token::<PostgresDialect>(); // :
    if !context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::RBracket) {
      PostgresDialect::parse_expression(context);
    }
  } else {
    PostgresDialect::parse_expression(context);
    if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::Colon) {
      // Slice: [n:m] or [n:]
      if !context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::RBracket) {
        PostgresDialect::parse_expression(context);
      }
    }
  }

  context.expect::<PostgresDialect>(
    OreqlSyntaxKind::RBracket,
    OreqlDiagnosticKind::ExpectedToken { expected: "]" },
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::SubscriptExpression);
}
