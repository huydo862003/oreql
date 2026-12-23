use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::RedshiftDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse `ALTER DATASHARE name {ADD|REMOVE|SET} ...`
/// (wired via alter dispatch table; cursor at DATASHARE)
pub fn parse_redshift_alter_datashare(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(KeywordDatashare));
  context.eat_next_significant_token::<RedshiftDialect>(); // DATASHARE
  RedshiftDialect::parse_name_reference(context);
  if !context.is_at_statement_end::<RedshiftDialect>() {
    let clause_kind = match context.next_significant_kind::<RedshiftDialect>() {
      KeywordAdd => AlterDatashareAddClause,
      KeywordSet => AlterDatashareSetClause,
      _ => AlterDatashareRemoveClause, // REMOVE (Identifier)
    };
    context.builder.start_node();
    while !context.is_at_statement_end::<RedshiftDialect>() {
      context.eat_next_significant_token::<RedshiftDialect>();
    }
    context.builder.finish_node(clause_kind);
  }
  context.builder.finish_node(AlterDatashareStatement);
}
