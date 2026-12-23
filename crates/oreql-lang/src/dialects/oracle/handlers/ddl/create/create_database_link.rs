use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `CREATE [PUBLIC] DATABASE LINK name ...`
#[inline]
pub fn parse_oracle_create_database_link(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // CREATE
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordPublic);
  context.eat_next_significant_token::<OracleDialect>(); // DATABASE
  context.eat_next_significant_token::<OracleDialect>(); // LINK
  OracleDialect::parse_name_reference(context);
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordConnect) {
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordTo);
    OracleDialect::parse_identifier(context);
    if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordIdentified) {
      context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordBy);
      OracleDialect::parse_identifier(context);
    }
  }
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordUsing) {
    OracleDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::CreateDatabaseLinkStatement);
}
