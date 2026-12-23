use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::HiveDialect;

/// [Dispatch handler] Parse `MSCK REPAIR TABLE tbl [ADD PARTITIONS]`
pub fn parse_msck_repair_statement(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordMsck));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // MSCK
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordRepair); // REPAIR
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordTable); // TABLE
  HiveDialect::parse_name_reference(context);
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordAdd) {
    context.eat_next_significant_token::<HiveDialect>(); // ADD
    context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordPartitions); // PARTITIONS
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::MsckRepairStatement);
}
