use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `ALTER SCHEMA s TRANSFER [class::]entity`
#[inline]
pub fn parse_tsql_alter_schema_transfer(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // TRANSFER
  TsqlDialect::parse_name_reference(context);
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::DColon) {
    TsqlDialect::parse_name_reference(context);
  }
}
