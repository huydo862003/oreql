use crate::OreqlSyntaxKind::*;
use crate::base_dialect::ParserContext;
use crate::dialects::RedshiftDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse `ATTACH {RLS|MASKING} POLICY name ON table [(...)] TO user`
/// (wired via statement dispatch)
pub fn parse_redshift_attach_policy(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(KeywordAttach));
  context.builder.start_node();
  while !context.is_at_statement_end::<RedshiftDialect>() {
    context.eat_next_significant_token::<RedshiftDialect>();
  }
  context.builder.finish_node(AttachPolicyStatement);
}

/// [Dispatch handler] Parse `DETACH {RLS|MASKING} POLICY name ON table [(...)] FROM user`
/// (wired via statement dispatch)
pub fn parse_redshift_detach_policy(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(KeywordDetach));
  context.builder.start_node();
  while !context.is_at_statement_end::<RedshiftDialect>() {
    context.eat_next_significant_token::<RedshiftDialect>();
  }
  context.builder.finish_node(DetachPolicyStatement);
}
