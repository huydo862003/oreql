use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse T-SQL `WITH RECOMPILE | SCHEMABINDING | ENCRYPTION ...`
/// on procedures/functions (wired via create procedure/function dispatch tables)
#[inline]
pub fn parse_tsql_routine_with(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // WITH
  loop {
    let kind = context.next_significant_kind::<TsqlDialect>();
    if kind.is_keyword_group() || kind == OreqlSyntaxKind::Identifier {
      context.eat_next_significant_token::<TsqlDialect>();
    } else {
      break;
    }
    if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
      break;
    }
  }
}

/// [Dispatch handler] Parse T-SQL `AS BEGIN ... END` or `AS RETURN (...)` or `AS stmt`
/// on procedures/functions (wired via create procedure/function dispatch tables)
#[inline]
pub fn parse_tsql_routine_as(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // AS
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordBegin) {
    context.parse_procedure_begin_end_block::<TsqlDialect>();
  } else {
    TsqlDialect::parse_statement(context);
  }
}
