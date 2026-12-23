use crate::base_dialect::ParserContext;
use crate::dialects::DuckdbDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse `CREATE TYPE ... AS STRUCT(fields)`
/// (wired via create type dispatch table on `create_type_as_clauses`)
#[inline]
pub fn parse_duckdb_create_type_as_struct(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<DuckdbDialect>(); // STRUCT
  context.parse_type_composite::<DuckdbDialect>();
}

/// [Dispatch handler] Parse `CREATE TYPE ... AS UNION(variants)`
/// (wired via create type dispatch table on `create_type_as_clauses`)
#[inline]
pub fn parse_duckdb_create_type_as_union(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<DuckdbDialect>(); // UNION
  context.parse_type_composite::<DuckdbDialect>();
}
