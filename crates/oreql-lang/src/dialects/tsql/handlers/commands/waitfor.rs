use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `WAITFOR { DELAY | TIME } expr` or `WAITFOR (stmt) [, TIMEOUT expr]`
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_waitfor_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // WAITFOR
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::LParen) {
    TsqlDialect::parse_statement(context);
    context.expect::<TsqlDialect>(
      OreqlSyntaxKind::RParen,
      crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma)
      && context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::Identifier)
    {
      TsqlDialect::parse_identifier(context); // TIMEOUT
      TsqlDialect::parse_expression(context);
    }
  } else {
    TsqlDialect::parse_identifier(context); // DELAY | TIME
    TsqlDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::WaitforStatement);
}
