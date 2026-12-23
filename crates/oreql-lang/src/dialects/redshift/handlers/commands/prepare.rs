use crate::OreqlSyntaxKind::*;
use crate::base_dialect::ParserContext;
use crate::dialects::RedshiftDialect;

/// [Dispatch handler] Parse `PREPARE name AS statement` (cursor at PREPARE)
pub fn parse_redshift_prepare(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(KeywordPrepare));
  context.builder.start_node();
  while !context.is_at_statement_end::<RedshiftDialect>() {
    context.eat_next_significant_token::<RedshiftDialect>();
  }
  context.builder.finish_node(PrepareStatement);
}

/// [Dispatch handler] Parse `DEALLOCATE [PREPARE] name` (cursor at DEALLOCATE)
pub fn parse_redshift_deallocate(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(KeywordDeallocate));
  context.builder.start_node();
  while !context.is_at_statement_end::<RedshiftDialect>() {
    context.eat_next_significant_token::<RedshiftDialect>();
  }
  context.builder.finish_node(DeallocateStatement);
}
