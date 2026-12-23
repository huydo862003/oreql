use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DuckdbDialect;

/// [Dispatch handler] Parse `RESET setting_name`
pub fn parse_reset_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordReset));
  context.eat_next_significant_token::<DuckdbDialect>(); // RESET
  DuckdbDialect::parse_identifier(context);
  context.builder.finish_node(OreqlSyntaxKind::ResetStatement);
}
