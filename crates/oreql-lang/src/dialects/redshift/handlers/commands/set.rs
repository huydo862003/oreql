use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::RedshiftDialect;

/// [Dispatch handler] Parse `SET TIME ZONE value` special form (after SET keyword was consumed)
/// (wired via `set_post_keyword_clauses`)
pub fn parse_redshift_set_time_zone(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordTimeZone)
  );
  context.eat_next_significant_token::<RedshiftDialect>(); // TIME ZONE
  RedshiftDialect::parse_expression(context);
}

/// [Dispatch handler] Parse `SET TRANSACTION ISOLATION LEVEL ...` special form (after SET keyword was consumed)
/// (wired via `set_post_keyword_clauses`)
pub fn parse_redshift_set_transaction(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordTransaction)
  );
  context.eat_next_significant_token::<RedshiftDialect>(); // TRANSACTION
  while !matches!(
    context.next_significant_kind::<RedshiftDialect>(),
    OreqlSyntaxKind::Eof
      | OreqlSyntaxKind::Semicolon
      | OreqlSyntaxKind::CustomStatementDelimiter
      | OreqlSyntaxKind::CustomBatchDelimiter
  ) {
    context.eat_next_significant_token::<RedshiftDialect>();
  }
}
