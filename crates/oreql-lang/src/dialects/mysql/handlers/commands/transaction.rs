use crate::OreqlSyntaxKind;
use crate::base_dialect::ParserContext;
use crate::dialects::MysqlDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse MySQL `WITH CONSISTENT SNAPSHOT` option in `START TRANSACTION`
/// (wired via `begin_post_keyword_clauses`)
pub fn parse_begin_with_consistent_snapshot(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordWith));
  context.eat_next_significant_token::<MysqlDialect>(); // WITH
  if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordConsistent) {
    context.eat_next_significant_token::<MysqlDialect>();
    if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordSnapshot) {
      context.eat_next_significant_token::<MysqlDialect>();
    }
  }
}
