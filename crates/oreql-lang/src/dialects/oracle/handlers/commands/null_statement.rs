use crate::base_dialect::ParserContext;
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `NULL;` (null statement) (wired via statement dispatch)
#[inline]
pub fn parse_oracle_null_statement(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // NULL
}
