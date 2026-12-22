use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::HiveDialect;

/// [Dispatch handler] Parse `IMPORT [TABLE t] FROM 'path' [LOCATION 'loc']` (wired via statement dispatch)
pub fn parse_import_table_statement(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordImport));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // IMPORT
  if context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordTable) {
    HiveDialect::parse_name_reference(context); // table name
  }
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordFrom);
  HiveDialect::parse_expression(context); // 'hdfs://path'
  if context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordLocation) {
    HiveDialect::parse_expression(context); // 'location'
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ImportTableStatement);
}
