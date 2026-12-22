use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DuckdbDialect;

/// [Dispatch handler] Parse `CHECKPOINT [database_name]`
pub fn parse_checkpoint_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(
    context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordCheckpoint)
  );
  context.eat_next_significant_token::<DuckdbDialect>(); // CHECKPOINT
  // Optional database name
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::Identifier) {
    DuckdbDialect::parse_identifier(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::CheckpointStatement);
}
