use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

use super::parse_tsql_object_clauses;

/// Parse T-SQL generic `CREATE <object> ...`
#[inline]
pub fn parse_tsql_create_object(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // CREATE
  parse_tsql_object_clauses(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::CreateObjectStatement);
}

/// Parse T-SQL `CREATE TYPE t AS TABLE (col defs...)`
#[inline]
pub fn parse_tsql_create_type_as_table(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // TABLE
  TsqlDialect::parse_create_table_schema(context);
}
