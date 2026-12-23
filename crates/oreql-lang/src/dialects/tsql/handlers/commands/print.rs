use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `PRINT expr`
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_print_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // PRINT
  TsqlDialect::parse_expression(context);
  context.builder.finish_node(OreqlSyntaxKind::PrintStatement);
}
