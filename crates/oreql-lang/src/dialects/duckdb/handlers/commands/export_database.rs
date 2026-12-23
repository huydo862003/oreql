use crate::OreqlSyntaxKind;
use crate::base_dialect::ParserContext;
use crate::dialects::DuckdbDialect;

/// [Dispatch handler] Parse `EXPORT DATABASE 'path' [WITH (options)]`
pub fn parse_export_database_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordExport));
  context.eat_next_significant_token::<DuckdbDialect>(); // EXPORT
  context.eat_next_significant_token::<DuckdbDialect>(); // DATABASE
  // Path string
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::String) {
    context.builder.start_node();
    context.eat_next_significant_token::<DuckdbDialect>();
    context.builder.finish_node(OreqlSyntaxKind::StringLiteral);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ExportDatabaseStatement);
}
