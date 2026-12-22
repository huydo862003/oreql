use crate::OreqlSyntaxKind::*;
use crate::base_dialect::ParserContext;
use crate::dialects::RedshiftDialect;

/// [Dispatch handler] Parse `UNLOAD ('query') TO 's3://...' [options...]`
pub fn parse_redshift_unload(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(KeywordUnload));
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // UNLOAD
  context.eat_next_significant_token::<RedshiftDialect>(); // (
  context.eat_next_significant_token::<RedshiftDialect>(); // 'query'
  context.eat_next_significant_token::<RedshiftDialect>(); // )
  context.eat_if::<RedshiftDialect>(KeywordTo);
  context.eat_next_significant_token::<RedshiftDialect>(); // 's3://...'
  // eat remaining options (IAM_ROLE, FORMAT AS, etc.)
  while !context.is_at_statement_end::<RedshiftDialect>() {
    context.eat_next_significant_token::<RedshiftDialect>();
  }
  context.builder.finish_node(UnloadStatement);
}
