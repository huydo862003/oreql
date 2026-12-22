use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `ALTER VIEW v AS select_stmt`
#[inline]
pub fn parse_tsql_alter_view_as(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // AS
  TsqlDialect::parse_dml_query_statement(context);
}
