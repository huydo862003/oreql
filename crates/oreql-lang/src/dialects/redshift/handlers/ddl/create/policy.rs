use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::RedshiftDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse `CREATE RLS POLICY name WITH (...) USING (...)`
/// (wired via create dispatch table; cursor at CREATE)
pub fn parse_redshift_create_rls_policy(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(KeywordCreate));
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // CREATE
  context.eat_next_significant_token::<RedshiftDialect>(); // RLS
  context.eat_next_significant_token::<RedshiftDialect>(); // POLICY
  RedshiftDialect::parse_name_reference(context);
  while !context.is_at_statement_end::<RedshiftDialect>() {
    context.eat_next_significant_token::<RedshiftDialect>();
  }
  context.builder.finish_node(CreateRlsPolicyStatement);
}

/// [Dispatch handler] Parse `CREATE MASKING POLICY name WITH (...) USING (...)`
/// (wired via create dispatch table; cursor at CREATE)
pub fn parse_redshift_create_masking_policy(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(KeywordCreate));
  context.builder.start_node();
  while !context.is_at_statement_end::<RedshiftDialect>() {
    context.eat_next_significant_token::<RedshiftDialect>();
  }
  context.builder.finish_node(CreateMaskingPolicyStatement);
}
