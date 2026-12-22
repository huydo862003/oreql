use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse Oracle `MERGE ... WHEN MATCHED THEN UPDATE SET ... [DELETE WHERE ...]`
/// (wired via `merge_when_actions`)
#[inline]
pub fn parse_oracle_merge_update(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // UPDATE
  OracleDialect::parse_set_clause(context);
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordWhere) {
    OracleDialect::parse_where_clause(context);
  }
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordDelete) {
    OracleDialect::parse_where_clause(context);
  }
}
