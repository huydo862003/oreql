use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DuckdbDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse `CREATE SEQUENCE ... START [=] n`
/// (wired via create sequence dispatch table on `create_sequence_clauses`)
pub fn parse_duckdb_sequence_start(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<DuckdbDialect>(); // START
  context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::Eq);
  DuckdbDialect::parse_expression(context);
}
