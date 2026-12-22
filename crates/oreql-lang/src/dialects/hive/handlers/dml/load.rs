use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::HiveDialect;

/// [Dispatch handler] Parse `LOAD DATA [LOCAL] INPATH 'path' [OVERWRITE] INTO TABLE tbl [PARTITION (...)]`
/// (wired via statement dispatch)
pub fn parse_load_data_statement(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordLoad));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // LOAD
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordData);
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordLocal);
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordInpath);
  HiveDialect::parse_expression(context); // path
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordOverwrite);
  if context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordInto) {
    context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordTable);
    HiveDialect::parse_name_reference(context);
  }
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordPartition) {
    super::super::parse_partition_spec(context);
  }
  context.builder.finish_node(OreqlSyntaxKind::LoadStatement);
}
