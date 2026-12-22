use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::HiveDialect;

/// [Dispatch handler] Parse `MSCK REPAIR TABLE tbl [ADD|DROP|SYNC PARTITIONS]`
pub fn parse_msck_repair_statement(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordMsck));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // MSCK
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordRepair); // REPAIR
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordTable); // TABLE
  HiveDialect::parse_name_reference(context);
  // Optional partition management clause: ADD, DROP, or SYNC
  if matches!(
    context.next_significant_kind::<HiveDialect>(),
    OreqlSyntaxKind::KeywordAdd | OreqlSyntaxKind::KeywordDrop | OreqlSyntaxKind::KeywordSync
  ) {
    context.eat_next_significant_token::<HiveDialect>(); // ADD | DROP | SYNC
    context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordPartitions); // PARTITIONS
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::MsckRepairStatement);
}
