use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse T-SQL `CREATE VIEW ... WITH SCHEMABINDING`
/// (wired via create view dispatch table on `create_view_clauses`)
#[inline]
pub fn parse_tsql_view_with_clause(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // WITH
  TsqlDialect::parse_identifier(context);
  while context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
    TsqlDialect::parse_identifier(context);
  }
}
