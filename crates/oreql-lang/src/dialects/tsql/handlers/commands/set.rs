use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// Parse T-SQL `SET TRANSACTION ISOLATION LEVEL ...`
#[inline]
pub fn parse_tsql_set_transaction(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // TRANSACTION
  // ISOLATION LEVEL <level>
  while context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::Identifier) {
    TsqlDialect::parse_identifier(context);
  }
}

/// Parse T-SQL `SET <OPT> <ON|OFF|val>`
#[inline]
pub fn parse_tsql_set_option(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // option keyword
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::Number)
    || context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::String)
  {
    TsqlDialect::parse_expression(context);
  } else {
    context.eat_next_significant_token::<TsqlDialect>(); // ON | OFF | ident
  }
}

/// Parse T-SQL `SET STATISTICS <IO|TIME|...> <ON|OFF>`
#[inline]
pub fn parse_tsql_set_statistics(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // STATISTICS
  context.eat_next_significant_token::<TsqlDialect>(); // IO | TIME | ...
  context.eat_next_significant_token::<TsqlDialect>(); // ON | OFF
}

/// Parse T-SQL `SET IDENTITY_INSERT tbl <ON|OFF>`
#[inline]
pub fn parse_tsql_set_identity_insert(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // IDENTITY_INSERT
  TsqlDialect::parse_table_reference(context);
  context.eat_next_significant_token::<TsqlDialect>(); // ON | OFF
}
