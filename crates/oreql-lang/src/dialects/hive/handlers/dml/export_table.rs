use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::HiveDialect;

/// [Dispatch handler] Parse `EXPORT TABLE t [PARTITION (...)] TO 'path'` (wired via statement dispatch)
pub fn parse_export_table_statement(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordExport));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // EXPORT
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordTable);
  HiveDialect::parse_name_reference(context); // table name
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordPartition) {
    super::super::parse_partition_spec(context);
  }
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordTo);
  HiveDialect::parse_expression(context); // 'hdfs://path'
  context
    .builder
    .finish_node(OreqlSyntaxKind::ExportTableStatement);
}
