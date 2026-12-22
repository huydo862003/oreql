use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::SqliteDialect;

/// [Dispatch handler] Parse `REINDEX [collation-name | table-name | index-name]`
/// (wired via statement dispatch table)
pub fn parse_reindex_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<SqliteDialect>(); // REINDEX
  // Optional target: collation name, table name, or index name
  let kind = context.next_significant_kind::<SqliteDialect>();
  if !matches!(
    kind,
    OreqlSyntaxKind::Eof | OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::CustomStatementDelimiter
  ) {
    SqliteDialect::parse_name_reference(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ReindexStatement);
}
