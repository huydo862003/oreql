use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext, PragmaConfig};
use crate::dialects::DuckdbDialect;

/// [Dispatch handler] Parse `PRAGMA name [= value | (value)]`
pub fn parse_pragma_statement(context: &mut ParserContext<'_>) {
  context.parse_pragma_statement::<DuckdbDialect>(&PragmaConfig::from_dialect::<
    DuckdbDialect,
  >());
}

/// [Dispatch handler] Parse `FORCE CHECKPOINT [database]`
pub fn parse_force_checkpoint_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordForce));
  context.eat_next_significant_token::<DuckdbDialect>(); // FORCE
  context.eat_next_significant_token::<DuckdbDialect>(); // CHECKPOINT
  // Optional database name
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::Identifier) {
    DuckdbDialect::parse_identifier(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::DuckdbForceCheckpointStatement);
}

/// [Dispatch handler] Parse `SUMMARIZE [TABLE] name`
pub fn parse_summarize_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordSummarize));
  context.eat_next_significant_token::<DuckdbDialect>(); // SUMMARIZE
  // Optional TABLE keyword
  context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::KeywordTable);
  // Parse the target (table name or SELECT)
  let next = context.next_significant_kind::<DuckdbDialect>();
  if !matches!(
    next,
    OreqlSyntaxKind::Eof | OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::CustomStatementDelimiter
  ) {
    DuckdbDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::DuckdbSummarizeStatement);
}
