use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `CREATE TRIGGER ... WHEN (expr)`
#[inline]
pub fn parse_oracle_trigger_when(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // WHEN
  OracleDialect::parse_expression(context);
}
