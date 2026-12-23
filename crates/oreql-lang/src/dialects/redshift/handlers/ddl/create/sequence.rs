use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::RedshiftDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse Redshift `CREATE SEQUENCE ... START n`
/// (wired via create sequence dispatch table)
pub fn parse_redshift_sequence_start(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<RedshiftDialect>(); // START
  context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::Eq);
  RedshiftDialect::parse_expression(context);
}
