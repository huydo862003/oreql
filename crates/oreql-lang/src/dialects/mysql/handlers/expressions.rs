use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ExpressionConfig, ParserContext};
use crate::dialects::MysqlDialect;

/// [Dispatch handler] Parse MySQL `expr -> path` JSON access infix expression
pub fn parse_json_access_expression(
  context: &mut ParserContext<'_>,
  config: &ExpressionConfig<'_>,
) {
  context.eat_next_significant_token::<MysqlDialect>();
  context.parse_expression_binding_power::<MysqlDialect>(config, 10);
  context
    .builder
    .finish_node(OreqlSyntaxKind::JsonAccessExpression);
}

/// [Dispatch handler] Parse MySQL `expr ->> path` JSON access text infix expression
pub fn parse_json_access_text_expression(
  context: &mut ParserContext<'_>,
  config: &ExpressionConfig<'_>,
) {
  context.eat_next_significant_token::<MysqlDialect>();
  context.parse_expression_binding_power::<MysqlDialect>(config, 10);
  context
    .builder
    .finish_node(OreqlSyntaxKind::JsonAccessTextExpression);
}

/// [Dispatch handler] Parse MySQL `expr MEMBER OF(json_array)` infix predicate
pub fn parse_member_of_expression(context: &mut ParserContext<'_>, _config: &ExpressionConfig<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordMember));
  context.eat_next_significant_token::<MysqlDialect>(); // MEMBER
  context.expect::<MysqlDialect>(
    OreqlSyntaxKind::KeywordOf,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "OF" },
  );
  context.expect::<MysqlDialect>(
    OreqlSyntaxKind::LParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  MysqlDialect::parse_expression(context);
  context.expect::<MysqlDialect>(
    OreqlSyntaxKind::RParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::MemberOfExpression);
}
