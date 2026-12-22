use crate::OreqlSyntaxKind::*;
use crate::base_dialect::ParserContext;
use crate::dialects::RedshiftDialect;

/// [Dispatch handler] Parse `CREATE MODEL name FROM (...) TARGET ... FUNCTION ... IAM_ROLE ...` (cursor at CREATE)
pub fn parse_redshift_create_model(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(KeywordCreate));
  context.builder.start_node();
  while !context.is_at_statement_end::<RedshiftDialect>() {
    context.eat_next_significant_token::<RedshiftDialect>();
  }
  context.builder.finish_node(CreateModelStatement);
}
