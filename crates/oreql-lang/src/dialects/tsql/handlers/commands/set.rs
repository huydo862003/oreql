use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `SET TRANSACTION ISOLATION LEVEL ...`
/// (wired via `set_post_keyword_clauses`)
#[inline]
pub fn parse_tsql_set_transaction(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // TRANSACTION
  // ISOLATION LEVEL <level>
  while !context.is_at_statement_end::<TsqlDialect>() {
    context.eat_next_significant_token::<TsqlDialect>();
  }
}

/// [Dispatch handler] Parse T-SQL `SET <OPT> <ON|OFF|val>`
/// (wired via `set_post_keyword_clauses`)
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

/// [Dispatch handler] Parse T-SQL `SET STATISTICS <IO|TIME|...> <ON|OFF>`
/// (wired via `set_post_keyword_clauses`)
#[inline]
pub fn parse_tsql_set_statistics(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // STATISTICS
  context.eat_next_significant_token::<TsqlDialect>(); // IO | TIME | ...
  context.eat_next_significant_token::<TsqlDialect>(); // ON | OFF
}

/// [Dispatch handler] Parse T-SQL `SET IDENTITY_INSERT tbl <ON|OFF>`
/// (wired via `set_post_keyword_clauses`)
#[inline]
pub fn parse_tsql_set_identity_insert(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // IDENTITY_INSERT
  TsqlDialect::parse_name_reference(context);
  context.eat_next_significant_token::<TsqlDialect>(); // ON | OFF
}
