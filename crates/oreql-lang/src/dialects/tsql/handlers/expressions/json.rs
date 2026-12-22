use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `JSON_ARRAY(expr, ... [NULL ON NULL | ABSENT ON NULL])`
#[inline]
pub fn parse_tsql_json_array(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // JSON_ARRAY
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::LParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  if !context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::RParen) {
    loop {
      TsqlDialect::parse_expression(context);
      if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
  }
  while !matches!(
    context.next_significant_kind::<TsqlDialect>(),
    OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
  ) {
    context.eat_next_significant_token::<TsqlDialect>();
  }
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::RParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(OreqlSyntaxKind::CallExpression);
}

/// [Dispatch handler] Parse T-SQL `JSON_OBJECT(key : val, ... [NULL ON NULL | ABSENT ON NULL])`
#[inline]
pub fn parse_tsql_json_object(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // JSON_OBJECT
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::LParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  if !context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::RParen) {
    loop {
      TsqlDialect::parse_expression(context);
      if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Colon) {
        TsqlDialect::parse_expression(context);
      }
      if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
  }
  while !matches!(
    context.next_significant_kind::<TsqlDialect>(),
    OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
  ) {
    context.eat_next_significant_token::<TsqlDialect>();
  }
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::RParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(OreqlSyntaxKind::CallExpression);
}
