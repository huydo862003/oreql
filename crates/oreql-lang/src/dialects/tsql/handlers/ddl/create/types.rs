use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `CREATE TYPE t AS TABLE (col defs...)`
/// (wired via create type dispatch table on `create_type_as_clauses`)
#[inline]
pub fn parse_tsql_create_type_as_table(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // TABLE
  TsqlDialect::parse_create_table_schema(context);
}
