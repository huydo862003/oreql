use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::SqliteDialect;

pub fn parse_trigger_when_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SqliteDialect>(OreqlSyntaxKind::KeywordWhen));
  context.builder.start_node();
  context.eat_next_significant_token::<SqliteDialect>(); // WHEN
  SqliteDialect::parse_expression(context);
  context.builder.finish_node(OreqlSyntaxKind::WhenClause);
}

/// Parse `REINDEX [collation-name | table-name | index-name]`
pub fn parse_reindex_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<SqliteDialect>(); // REINDEX
  // Optional target: collation name, table name, or index name
  let kind = context.next_significant_kind::<SqliteDialect>();
  if !matches!(
    kind,
    OreqlSyntaxKind::Eof | OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::CustomStatementDelimiter
  ) {
    SqliteDialect::parse_table_reference(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ReindexStatement);
}
