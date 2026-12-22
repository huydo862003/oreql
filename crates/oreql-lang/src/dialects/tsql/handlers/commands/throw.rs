use crate::OreqlSyntaxKind;
use crate::base_dialect::ParserContext;
use crate::dialects::TsqlDialect;

use crate::dialects::tsql::handlers::dml::parse_tsql_expression_list;

/// [Dispatch handler] Parse T-SQL `THROW [error_number, message, state]`
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_throw_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // THROW
  if !context.is_at_statement_end::<TsqlDialect>() {
    parse_tsql_expression_list(context);
  }
  context.builder.finish_node(OreqlSyntaxKind::ThrowStatement);
}
