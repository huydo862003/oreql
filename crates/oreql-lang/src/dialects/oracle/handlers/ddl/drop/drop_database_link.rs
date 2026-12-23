use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `DROP DATABASE LINK name` (node started by base `parse_drop`)
#[inline]
pub fn parse_oracle_drop_database_link(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // DATABASE
  context.eat_next_significant_token::<OracleDialect>(); // LINK
  OracleDialect::parse_name_reference(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::DropDatabaseLinkStatement);
}

/// [Dispatch handler] Parse Oracle `DROP PUBLIC DATABASE LINK name` (node started by base `parse_drop`)
#[inline]
pub fn parse_oracle_drop_public_database_link(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // PUBLIC
  context.eat_next_significant_token::<OracleDialect>(); // DATABASE
  context.eat_next_significant_token::<OracleDialect>(); // LINK
  OracleDialect::parse_name_reference(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::DropDatabaseLinkStatement);
}
