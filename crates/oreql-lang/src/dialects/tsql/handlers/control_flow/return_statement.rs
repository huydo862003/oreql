use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `RETURN [expr]` statement
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_return_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // RETURN
  if !context.is_at_statement_end::<TsqlDialect>() {
    TsqlDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ReturnStatement);
}
