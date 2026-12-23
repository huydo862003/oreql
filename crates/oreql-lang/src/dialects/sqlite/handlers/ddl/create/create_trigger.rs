use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::SqliteDialect;

/// [Dispatch handler] Parse `WHEN expr` clause inside CREATE TRIGGER
/// (wired via create trigger dispatch table)
pub fn parse_trigger_when_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SqliteDialect>(OreqlSyntaxKind::KeywordWhen));
  context.builder.start_node();
  context.eat_next_significant_token::<SqliteDialect>(); // WHEN
  SqliteDialect::parse_expression(context);
  context.builder.finish_node(OreqlSyntaxKind::WhenClause);
}
