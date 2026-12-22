use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DuckdbDialect;

/// [Dispatch handler] Parse `DETACH [DATABASE] [IF EXISTS] name`
/// (wired via statement dispatch table)
pub fn parse_detach_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordDetach));
  context.eat_next_significant_token::<DuckdbDialect>(); // DETACH
  context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::KeywordDatabase);
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordIf) {
    context.parse_if_exists_clause::<DuckdbDialect>();
  }
  DuckdbDialect::parse_name_reference(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::DetachStatement);
}
