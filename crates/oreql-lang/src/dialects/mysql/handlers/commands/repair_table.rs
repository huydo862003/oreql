use crate::OreqlSyntaxKind::*;
use crate::base_dialect::ParserContext;
use crate::dialects::MysqlDialect;

/// [Dispatch handler] Parse `REPAIR TABLE t` (wired via statement dispatch)
pub fn parse_mysql_repair_table(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(KeywordRepair));
  context.builder.start_node();
  while !context.is_at_statement_end::<MysqlDialect>() {
    context.eat_next_significant_token::<MysqlDialect>();
  }
  context.builder.finish_node(RepairTableStatement);
}
