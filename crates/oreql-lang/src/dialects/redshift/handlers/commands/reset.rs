use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::RedshiftDialect;

/// [Dispatch handler] Parse `RESET { setting_name | ALL }` (wired via statement dispatch)
pub fn parse_redshift_reset_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordReset));
  context.eat_next_significant_token::<RedshiftDialect>(); // RESET
  if !context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::KeywordAll) {
    RedshiftDialect::parse_identifier(context);
  }
  context.builder.finish_node(OreqlSyntaxKind::ResetStatement);
}
