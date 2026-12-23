use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::RedshiftDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse Redshift `ALTER SEQUENCE ... RESTART [WITH n]`
/// (wired via alter sequence dispatch table)
pub fn parse_redshift_sequence_restart(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<RedshiftDialect>(); // RESTART
  if context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::KeywordWith) {
    RedshiftDialect::parse_expression(context);
  }
}
