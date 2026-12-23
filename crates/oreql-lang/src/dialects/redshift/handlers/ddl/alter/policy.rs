use crate::OreqlSyntaxKind::*;
use crate::base_dialect::ParserContext;
use crate::dialects::RedshiftDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse `ALTER MASKING POLICY name ...`
/// (wired via alter dispatch table; cursor at MASKING)
pub fn parse_redshift_alter_masking_policy(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(KeywordMasking));
  while !context.is_at_statement_end::<RedshiftDialect>() {
    context.eat_next_significant_token::<RedshiftDialect>();
  }
  context.builder.finish_node(AlterMaskingPolicyStatement);
}
