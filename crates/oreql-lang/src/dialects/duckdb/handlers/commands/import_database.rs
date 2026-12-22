use crate::OreqlSyntaxKind;
use crate::base_dialect::ParserContext;
use crate::dialects::DuckdbDialect;

/// [Dispatch handler] Parse `IMPORT DATABASE 'path'`
pub fn parse_import_database_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordImport));
  context.eat_next_significant_token::<DuckdbDialect>(); // IMPORT
  context.eat_next_significant_token::<DuckdbDialect>(); // DATABASE
  // Path string
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::String) {
    context.builder.start_node();
    context.eat_next_significant_token::<DuckdbDialect>();
    context.builder.finish_node(OreqlSyntaxKind::StringLiteral);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ImportDatabaseStatement);
}
