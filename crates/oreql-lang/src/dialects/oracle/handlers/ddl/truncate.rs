use crate::OreqlSyntaxKind;
use crate::base_dialect::ParserContext;
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `TRUNCATE TABLE ... DROP [STORAGE]`
#[inline]
pub fn parse_oracle_truncate_drop_storage(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // DROP
  if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
    context.eat_next_significant_token::<OracleDialect>(); // STORAGE
  }
}
