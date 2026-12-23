use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DuckdbDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse `ALTER <object> OWNER TO role`
/// (wired via alter dispatch tables for multiple object types)
pub fn parse_duckdb_owner_to(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<DuckdbDialect>(); // OWNER
  context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::KeywordTo);
  DuckdbDialect::parse_identifier(context);
}

/// [Dispatch handler] Parse `ON ALL {TABLES|SEQUENCES|VIEWS|FUNCTIONS|PROCEDURES} IN SCHEMA schema_name`
/// (wired via grant target dispatch table)
pub fn parse_duckdb_grant_all_in_schema(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<DuckdbDialect>(); // ALL
  context.eat_next_significant_token::<DuckdbDialect>(); // TABLES | SEQUENCES | VIEWS | FUNCTIONS | PROCEDURES
  context.eat_next_significant_token::<DuckdbDialect>(); // IN
  context.eat_next_significant_token::<DuckdbDialect>(); // SCHEMA
  DuckdbDialect::parse_name_reference(context);
}
