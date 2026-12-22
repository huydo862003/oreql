use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `CREATE TYPE ... AS OBJECT (...)` composite type body
#[inline]
pub fn parse_oracle_create_type_as_object(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // OBJECT
  context.parse_type_composite::<OracleDialect>();
}

/// [Dispatch handler] Parse Oracle `CREATE TYPE ... AS TABLE OF type`
#[inline]
pub fn parse_oracle_create_type_as_table_of(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // TABLE
  context.eat_next_significant_token::<OracleDialect>(); // OF
  OracleDialect::parse_data_type(context);
}

/// [Dispatch handler] Parse Oracle `CREATE TYPE ... AS VARRAY(n) OF type`
#[inline]
pub fn parse_oracle_create_type_as_varray(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // VARRAY
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::LParen) {
    context.eat_next_significant_token::<OracleDialect>(); // (
    OracleDialect::parse_expression(context); // n
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::RParen);
  }
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordOf);
  OracleDialect::parse_data_type(context);
}
