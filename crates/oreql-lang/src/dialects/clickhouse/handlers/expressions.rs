use crate::OreqlDiagnosticKind;
use crate::OreqlSyntaxKind::{self, *};
use crate::base_dialect::{DialectParser, ExpressionConfig, ParserContext};
use crate::dialects::ClickhouseDialect;

/// [Dispatch handler] Parse `lambda params: expr` colon-lambda (prefix atom)
///
/// ClickHouse supports two lambda forms inside higher-order functions:
/// - Arrow form: `x -> x + 1` (handled by base infix Arrow)
/// - Colon form: `lambda x: x + 1` (this handler)
pub fn parse_clickhouse_lambda_colon(context: &mut ParserContext<'_>, _config: &ExpressionConfig) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordLambda));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // lambda
  // Parse parameter(s): single identifier or tuple `(a, b)`
  if context.is_at_significant_kind::<ClickhouseDialect>(LParen) {
    context.eat_next_significant_token::<ClickhouseDialect>(); // (
    ClickhouseDialect::parse_identifier(context);
    while context.eat_if::<ClickhouseDialect>(Comma) {
      ClickhouseDialect::parse_identifier(context);
    }
    context.expect::<ClickhouseDialect>(
      RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  } else {
    ClickhouseDialect::parse_identifier(context);
  }
  context.expect::<ClickhouseDialect>(
    Colon,
    OreqlDiagnosticKind::ExpectedToken { expected: ":" },
  );
  ClickhouseDialect::parse_expression(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::LambdaExpression);
}

/// [Dispatch handler] Parse `expr APPLY(func)` ClickHouse COLUMNS postfix modifier (infix)
///
/// Called after `start_node_at(checkpoint)` wraps the LHS expression.
pub fn parse_clickhouse_apply_modifier(
  context: &mut ParserContext<'_>,
  _config: &ExpressionConfig,
) {
  context.eat_next_significant_token::<ClickhouseDialect>(); // APPLY
  context.expect::<ClickhouseDialect>(
    LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  ClickhouseDialect::parse_expression(context);
  context.expect::<ClickhouseDialect>(
    RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::ApplyExpression);
}
